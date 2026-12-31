//! 监护进程与工作进程。读取任务崩溃只影响工作进程，由监护进程记录原因并重启。

use super::{
    link,
    state::{Home, Stop},
};
use crate::readonly::Source;
use mail_parser::DateTime;
use std::{
    io::Read,
    process::{Child, Command, Stdio},
    thread::sleep,
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};

const STEP: Duration = Duration::from_millis(200);
/// 运行超过一分钟视为恢复正常，重新计算失败次数。
const HEALTHY: Duration = Duration::from_secs(60);
const ATTEMPTS: u32 = 5;

/// 标准错误已指向日志文件。
fn log(message: &str) {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_secs());
    let time = DateTime::from_timestamp(seconds.cast_signed()).to_rfc3339();
    eprintln!("{time} {message}");
}

pub fn supervise() -> Result<(), String> {
    let home = Home::open()?;
    let Some(_lock) = home.lock()? else {
        return Ok(());
    };
    let mut failures = 0;
    loop {
        let begin = Instant::now();
        let ended = match spawn() {
            Ok(mut child) => {
                log(&format!("后台服务启动，进程 {}", child.id()));
                watch(&home, &mut child)
            }
            Err(message) => Some(message),
        };
        let Some(reason) = ended else {
            home.withdraw();
            log("后台服务按命令停止");
            return Ok(());
        };
        home.withdraw();
        if begin.elapsed() >= HEALTHY {
            failures = 0;
        }
        failures += 1;
        if failures > ATTEMPTS {
            log(&format!(
                "后台服务异常退出（{reason}），连续失败 {ATTEMPTS} 次重启，已放弃"
            ));
            return home.mark(Stop::Failed);
        }
        let delay = Duration::from_secs(1 << (failures - 1));
        log(&format!(
            "后台服务异常退出（{reason}），{} 秒后重启",
            delay.as_secs()
        ));
        if !pause(&home, delay) {
            log("后台服务按命令停止");
            return Ok(());
        }
    }
}

fn spawn() -> Result<Child, String> {
    let program = std::env::current_exe().map_err(|_| "无法确定程序位置")?;
    // 工作进程通过这条管道得知监护进程是否还在，避免留下无人管理的服务。
    Command::new(program)
        .args(["service", "run"])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .spawn()
        .map_err(|_| "无法启动工作进程".into())
}

/// 收到停止命令时结束工作进程并返回空，否则返回异常退出的原因。
/// 读取操作不修改邮箱，直接结束不会损坏数据，也能停止失去响应的进程。
fn watch(home: &Home, child: &mut Child) -> Option<String> {
    loop {
        match child.try_wait() {
            Ok(Some(status)) => return Some(status.to_string()),
            Ok(None) => {}
            Err(_) => return Some("无法检查进程状态".into()),
        }
        if home.stopping() {
            let _ = child.kill();
            let _ = child.wait();
            return None;
        }
        sleep(STEP);
    }
}

/// 等待期间收到停止命令则返回 false。
fn pause(home: &Home, delay: Duration) -> bool {
    let begin = Instant::now();
    while begin.elapsed() < delay {
        if home.stopping() {
            return false;
        }
        sleep(STEP);
    }
    true
}

pub fn work() -> Result<(), String> {
    let home = Home::open()?;
    std::thread::spawn(|| {
        let _ = std::io::stdin().read(&mut [0]);
        log("监护进程意外结束，后台服务随之退出");
        std::process::exit(1);
    });
    link::run(link::listen(&home, Source::local()?))
}
