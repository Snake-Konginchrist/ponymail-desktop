//! 与桌面窗口无关的后台读取服务。
//!
//! 监护进程持有文件锁并负责重启，工作进程在本机回环地址上提供只读服务。
//! 启动和停止只通过这里的命令完成，关闭窗口或 MCP 调用方都不影响它们。

mod link;
mod state;
mod supervisor;

pub use link::bridge;
pub use supervisor::{supervise, work};

use state::{Home, Stop};
use std::{
    path::PathBuf,
    process::{Command, Stdio},
    thread::sleep,
    time::{Duration, Instant},
};

const STEP: Duration = Duration::from_millis(100);

/// 命令的结果说明。running 供脚本通过退出码判断。
pub struct Status {
    pub running: bool,
    pub text: String,
}

pub fn start() -> Result<String, String> {
    launch(&Home::open()?)
}

fn launch(home: &Home) -> Result<String, String> {
    if home.locked()? {
        if home.stopping() {
            return Err("后台服务正在停止，请稍后再启动".into());
        }
        return match link::ping(home) {
            Ok(pid) => Ok(format!("后台服务已在运行，进程 {pid}")),
            Err(_) => Err(format!("后台服务正在重启，请查看日志：{}", home.log())),
        };
    }
    home.reset()?;
    let program = program()?;
    let mut command = Command::new(program);
    command
        .args(["service", "supervise"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(home.append()?);
    detach(&mut command);
    let mut child = command.spawn().map_err(|_| "无法启动后台服务")?;
    let begin = Instant::now();
    while begin.elapsed() < Duration::from_secs(15) {
        if let Ok(pid) = link::ping(home) {
            return Ok(format!("后台服务已启动，进程 {pid}\n日志：{}", home.log()));
        }
        // 同时执行两次启动时，后到的监护进程会让位，此时继续等待先到的那个。
        if child.try_wait().is_ok_and(|code| code.is_some()) && !home.locked()? {
            break;
        }
        sleep(STEP);
    }
    Err(format!("后台服务启动失败，请查看日志：{}", home.log()))
}

/// AppImage 的程序位于临时挂载点，启动它的命令退出后就会消失，必须改用 AppImage 文件本身。
/// 环境变量可能继承自另一个 AppImage，因此还要确认当前程序确实在它的挂载点内。
fn program() -> Result<PathBuf, String> {
    let current = std::env::current_exe().map_err(|_| "无法确定程序位置")?;
    let image = std::env::var_os("APPIMAGE").map(PathBuf::from);
    let mount = std::env::var_os("APPDIR").map(PathBuf::from);
    Ok(stable(current, image, mount))
}

fn stable(current: PathBuf, image: Option<PathBuf>, mount: Option<PathBuf>) -> PathBuf {
    match (image, mount) {
        (Some(image), Some(mount)) if current.starts_with(&mount) => image,
        _ => current,
    }
}

/// 先留下停止标记，再等监护进程退出。即使工作进程没有响应也能停止。
pub fn stop() -> Result<String, String> {
    let home = Home::open()?;
    let running = home.locked()?;
    home.mark(Stop::Requested)?;
    if !running {
        return Ok("后台服务没有运行".into());
    }
    let begin = Instant::now();
    while begin.elapsed() < Duration::from_secs(10) {
        if !home.locked()? {
            return Ok("后台服务已停止".into());
        }
        sleep(STEP);
    }
    Err(format!("后台服务未能停止，请查看日志：{}", home.log()))
}

/// 更新程序前临时停止。不保留停止标记，Agent 下次连接时会启动新版服务；
/// 用户自己停止的服务保持停止。
pub fn pause() -> Result<(), String> {
    let home = Home::open()?;
    if home.locked()? {
        stop()?;
        home.reset()?;
    }
    Ok(())
}

pub fn status() -> Result<Status, String> {
    let home = Home::open()?;
    let running = home.locked()?;
    let text = if running {
        match link::ping(&home) {
            Ok(pid) => format!("后台服务正在运行，进程 {pid}"),
            Err(_) => "后台服务异常退出，正在自动重启".into(),
        }
    } else {
        match home.stop_reason() {
            Some(Stop::Requested) => "后台服务已停止".into(),
            Some(Stop::Failed) => "后台服务连续异常退出，已放弃自动重启".into(),
            // 正常停止会清理连接信息，残留说明进程是被强制结束的。
            None if home.endpoint().is_some() => {
                "后台服务已意外终止（可能是电脑重启或进程被强制结束）".into()
            }
            None => "后台服务尚未启动".into(),
        }
    };
    Ok(Status {
        running,
        text: format!("{text}\n日志：{}", home.log()),
    })
}

/// MCP 调用方只需配置一条命令，因此服务没有运行时代为启动。
/// 用户主动停止或服务反复失败后不再自动启动，否则停止命令会失去作用。
fn ensure(home: &Home) -> Result<(), String> {
    if home.locked()? && !home.stopping() {
        return Ok(());
    }
    match home.stop_reason() {
        Some(Stop::Requested) => Err("后台服务已被停止，请先运行 service start".into()),
        Some(Stop::Failed) => Err(format!(
            "后台服务连续异常退出，请查看日志后运行 service start：{}",
            home.log()
        )),
        None => {
            eprintln!("{}", launch(home)?);
            Ok(())
        }
    }
}

/// 脱离当前终端会话，关闭终端、窗口或 Agent 时不会一并结束。
#[cfg(unix)]
fn detach(command: &mut Command) {
    use std::os::unix::process::CommandExt;
    // SAFETY: setsid 是异步信号安全函数，在 fork 之后、exec 之前调用符合要求。
    unsafe {
        command.pre_exec(|| {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            Ok(())
        });
    }
}

#[cfg(windows)]
fn detach(command: &mut Command) {
    use std::os::windows::process::CommandExt;
    // DETACHED_PROCESS 与 CREATE_NEW_PROCESS_GROUP：不附着控制台，也不接收 Ctrl+C。
    command.creation_flags(0x0000_0008 | 0x0000_0200);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn appimage_is_used_only_for_its_own_program() {
        let path = |text: &str| PathBuf::from(text);
        let (image, mount) = (Some(path("/a/Pony.AppImage")), Some(path("/tmp/.mount_x")));
        let inside = path("/tmp/.mount_x/usr/bin/ponymail-desktop");
        let installed = path("/usr/bin/ponymail-desktop");
        assert_eq!(
            stable(inside.clone(), image.clone(), mount.clone()),
            path("/a/Pony.AppImage")
        );
        assert_eq!(stable(installed.clone(), image, mount), installed);
        assert_eq!(stable(inside.clone(), None, None), inside);
    }
}
