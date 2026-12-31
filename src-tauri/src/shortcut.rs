//! 在 macOS 上安装短命令 ponymail。拖放安装的应用没有机会执行安装脚本，
//! 因此由用户从应用菜单主动安装。Windows 由安装程序处理，见 windows/hooks.nsh。

use rfd::{MessageButtons, MessageDialog, MessageLevel};
use std::{fs, io::ErrorKind, os::unix::fs::symlink, path::Path, process::Command};
use tauri::{
    AppHandle, Wry,
    menu::{Menu, MenuEvent, MenuItem, MenuItemKind, PredefinedMenuItem},
};

const ID: &str = "install-command";
const PROGRAM: &str = "ponymail-desktop";
/// 系统默认的命令搜索目录，不需要修改用户的终端配置。
const LINK: &str = "/usr/local/bin/ponymail";
/// 路径以参数传入并由 quoted form 转义，不拼接进脚本。
const SCRIPT: &str = r#"on run argv
do shell script "/bin/mkdir -p " & quoted form of item 1 of argv & " && /bin/ln -sfn " & quoted form of item 2 of argv & " " & quoted form of item 3 of argv with administrator privileges
end run"#;

/// 在系统默认菜单的应用菜单中加入一项，其余保持不变。
pub fn menu(app: &AppHandle) -> tauri::Result<Menu<Wry>> {
    let menu = Menu::default(app)?;
    if let Some(MenuItemKind::Submenu(first)) = menu.items()?.first() {
        let item = MenuItem::with_id(app, ID, "安装 ponymail 命令…", true, None::<&str>)?;
        first.insert_items(&[&item, &PredefinedMenuItem::separator(app)?], 2)?;
    }
    Ok(menu)
}

pub fn handle(app: &AppHandle, event: MenuEvent) {
    if event.id() != ID {
        return;
    }
    let app = app.clone();
    // 等待用户输入系统密码时不能阻塞界面，结果对话框则必须回到主线程显示。
    std::thread::spawn(move || {
        let (level, text) = match install() {
            Ok(text) => (MessageLevel::Info, text),
            Err(text) => (MessageLevel::Error, text),
        };
        let _ = app.run_on_main_thread(move || {
            MessageDialog::new()
                .set_level(level)
                .set_title("ponymail 命令")
                .set_description(text)
                .set_buttons(MessageButtons::Ok)
                .show();
        });
    });
}

fn install() -> Result<String, String> {
    let program = std::env::current_exe()
        .and_then(fs::canonicalize)
        .map_err(|_| "无法确定程序位置")?;
    // 从磁盘映像或隔离位置运行时，路径在退出后就会失效。
    if program.starts_with("/Volumes") || program.iter().any(|part| part == "AppTranslocation") {
        return Err("请先把 Pony Mail 拖到“应用程序”，再从那里打开并安装命令".into());
    }
    let link = Path::new(LINK);
    if !place(&program, link)? {
        elevate(&program, link)?;
    }
    if fs::read_link(link).ok().as_deref() != Some(&program) {
        return Err("命令没有安装成功，请重试".into());
    }
    Ok("已安装。打开新的终端窗口，输入 ponymail 即可使用".into())
}

/// 返回 false 表示需要管理员权限。只替换指向小马邮箱的旧链接，不覆盖其他程序。
fn place(program: &Path, link: &Path) -> Result<bool, String> {
    match fs::read_link(link) {
        Ok(old) if old == program => return Ok(true),
        Ok(old) if old.file_name().is_some_and(|name| name == PROGRAM) => {}
        Err(err) if err.kind() == ErrorKind::NotFound => {}
        _ => return Err(format!("{} 已被其他程序占用，没有改动它", link.display())),
    }
    // 先建临时链接再替换，中途失败时旧命令仍然可用。
    let draft = link.with_extension("new");
    let _ = fs::remove_file(&draft);
    match symlink(program, &draft).and_then(|()| fs::rename(&draft, link)) {
        Ok(()) => Ok(true),
        Err(err)
            if matches!(
                err.kind(),
                ErrorKind::PermissionDenied | ErrorKind::NotFound
            ) =>
        {
            Ok(false)
        }
        Err(_) => Err("无法创建命令链接".into()),
    }
}

/// 密码由系统对话框收取，应用不会接触到。
fn elevate(program: &Path, link: &Path) -> Result<(), String> {
    let folder = link.parent().ok_or("命令位置无效")?;
    let output = Command::new("/usr/bin/osascript")
        .args(["-e", SCRIPT])
        .args([folder, program, link])
        .output()
        .map_err(|_| "无法请求管理员权限")?;
    if output.status.success() {
        Ok(())
    } else {
        Err("没有取得管理员权限，命令未安装".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn link_replaces_only_our_own_command() {
        let dir = std::env::temp_dir().join(format!("ponymail-link-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&dir).unwrap();
        let link = dir.join("ponymail");
        let (old, new) = (
            dir.join("old app/ponymail-desktop"),
            dir.join("ponymail-desktop"),
        );
        for program in [&old, &new, &new] {
            assert!(place(program, &link).unwrap());
            assert_eq!(&fs::read_link(&link).unwrap(), program);
        }
        // 其他程序的链接和普通文件都不能覆盖。
        fs::remove_file(&link).unwrap();
        symlink("/bin/ls", &link).unwrap();
        assert!(place(&new, &link).is_err());
        fs::remove_file(&link).unwrap();
        fs::write(&link, "x").unwrap();
        assert!(place(&new, &link).is_err());
        assert_eq!(fs::read_to_string(&link).unwrap(), "x");
        // 目录不存在时改走管理员授权。
        assert!(!place(&new, &dir.join("missing/ponymail")).unwrap());
        fs::remove_dir_all(dir).unwrap();
    }

    /// 去掉授权部分实际执行脚本，确认含空格和引号的路径不会被当作命令。
    #[test]
    fn script_quotes_paths() {
        let dir = std::env::temp_dir().join(format!("pony 'mail' $x {}", uuid::Uuid::new_v4()));
        let (folder, program) = (dir.join("bin"), dir.join("a \"b\"/ponymail-desktop"));
        let link = folder.join("ponymail");
        let status = Command::new("/usr/bin/osascript")
            .args(["-e", &SCRIPT.replace(" with administrator privileges", "")])
            .args([&folder, &program, &link])
            .status()
            .unwrap();
        assert!(status.success());
        assert_eq!(fs::read_link(&link).unwrap(), program);
        fs::remove_dir_all(dir).unwrap();
    }
}
