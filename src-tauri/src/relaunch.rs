//! 更新后在 macOS 上重新打开应用。
//!
//! 旧进程退出之前就打开新的，系统会认为同时运行着两个应用，在程序坞里多显示一个图标，
//! 而不是使用用户固定的那一个。因此先安排好，再退出，确认退出后才打开。
use std::{
    io,
    os::unix::process::CommandExt,
    path::Path,
    process::{Command, Stdio},
};

/// 最多等待 30 秒。系统登记进程退出可能稍有延迟，此时打开会失败，因此再试几次。
const SCRIPT: &str = r#"
n=0
while kill -0 "$1" 2>/dev/null && [ "$n" -lt 300 ]; do sleep 0.1; n=$((n + 1)); done
for _ in 1 2 3 4 5; do "$3" "$2" && exit 0; sleep 0.5; done
"#;

/// 返回 false 表示程序没有打包成应用，应使用通常的重启方式。
pub fn after_exit() -> io::Result<bool> {
    let program = std::env::current_exe()?;
    let Some(bundle) = bundle_of(&program) else {
        return Ok(false);
    };
    open_after(std::process::id(), bundle, "/usr/bin/open")?;
    Ok(true)
}

fn bundle_of(program: &Path) -> Option<&Path> {
    let folder = program.parent()?;
    let bundle = folder.parent()?.parent()?;
    (folder.ends_with("Contents/MacOS") && bundle.extension()? == "app").then_some(bundle)
}

/// 参数单独传递而不拼进脚本，路径里的空格和引号不会被解释。
fn open_after(pid: u32, bundle: &Path, open: &str) -> io::Result<()> {
    Command::new("/bin/sh")
        .args(["-c", SCRIPT, "relaunch", &pid.to_string()])
        .arg(bundle)
        .arg(open)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        // 独立的进程组，不会随应用一起结束。
        .process_group(0)
        .spawn()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{thread::sleep, time::Duration};

    #[test]
    fn only_packaged_programs_have_a_bundle() {
        let packaged = Path::new("/Applications/Pony Mail.app/Contents/MacOS/ponymail-desktop");
        assert_eq!(
            bundle_of(packaged),
            Some(Path::new("/Applications/Pony Mail.app"))
        );
        assert_eq!(bundle_of(Path::new("/work/target/debug/app")), None);
    }

    #[test]
    fn opens_only_after_the_process_has_exited() {
        // 用 touch 代替 open，文件出现即表示已经执行。
        let opened = std::env::temp_dir().join(format!("it's opened {}", uuid::Uuid::new_v4()));
        let mut running = Command::new("/bin/sleep").arg("30").spawn().unwrap();
        open_after(running.id(), &opened, "/usr/bin/touch").unwrap();
        sleep(Duration::from_millis(500));
        assert!(!opened.exists());

        running.kill().unwrap();
        running.wait().unwrap();
        let appeared = (0..50).any(|_| {
            sleep(Duration::from_millis(100));
            opened.exists()
        });
        assert!(appeared);
        std::fs::remove_file(opened).unwrap();
    }
}
