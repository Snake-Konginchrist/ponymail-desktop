//! 不启动界面的命令入口：MCP、后台服务和命令行读信。
//! 结果写到标准输出，错误写到标准错误并返回非零退出码。

mod check;
mod mail;
mod text;

use crate::service;
use clap::{Parser, Subcommand};

/// 小马邮箱桌面版。不带命令运行时打开界面。
#[derive(Parser)]
#[command(name = "ponymail-desktop", version, arg_required_else_help = true)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// 供 MCP 客户端调用，通过标准输入输出连接后台服务
    Mcp,
    /// 管理后台读取服务，与桌面窗口无关
    #[command(subcommand)]
    Service(Service),
    /// 直接读信，不经过 MCP 和后台服务，用于排查问题
    #[command(subcommand)]
    Mail(mail::Mail),
}

#[derive(Subcommand)]
enum Service {
    /// 在后台启动
    Start,
    /// 停止，之后不会自动启动
    Stop,
    /// 查看是否在运行，未运行时退出码为 3
    Status,
    #[command(hide = true)]
    Supervise,
    #[command(hide = true)]
    Run,
}

/// macOS 从访达启动应用时可能附带 -psn 参数，不能当作命令。
pub fn requested() -> bool {
    std::env::args()
        .nth(1)
        .is_some_and(|first| !first.starts_with("-psn"))
}

pub fn run() {
    #[cfg(windows)]
    attach_console();
    let result = match Cli::parse().command {
        Command::Mcp => service::bridge(),
        Command::Service(command) => manage(command),
        Command::Mail(command) => mail::run(command),
    };
    // 标准输入的读取线程可能仍在等待，直接结束进程，不等它返回。
    std::process::exit(match result {
        Ok(()) => 0,
        Err(message) => {
            eprintln!("错误：{message}");
            1
        }
    });
}

fn manage(command: Service) -> Result<(), String> {
    match command {
        Service::Start => println!("{}", service::start()?),
        Service::Stop => println!("{}", service::stop()?),
        Service::Status => {
            let status = service::status()?;
            println!("{}", status.text);
            if !status.running {
                std::process::exit(3);
            }
        }
        Service::Supervise => service::supervise()?,
        Service::Run => service::work()?,
    }
    Ok(())
}

/// 正式版在 Windows 上是窗口程序，需要附着到调用它的控制台才能显示文字。
/// 输出已被重定向时系统保留原有句柄，MCP 的管道不受影响。
#[cfg(windows)]
fn attach_console() {
    use windows_sys::Win32::System::Console::{
        ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE,
    };
    // SAFETY: 两个函数都没有指针参数。没有父控制台时 AttachConsole 仅返回失败。
    unsafe {
        if GetStdHandle(STD_OUTPUT_HANDLE).is_null() {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn commands_are_valid_and_cannot_change_mail() {
        let cli = Cli::command();
        cli.clone().debug_assert();
        let mail = cli.find_subcommand("mail").unwrap();
        let names: Vec<_> = mail.get_subcommands().map(|c| c.get_name()).collect();
        assert_eq!(
            names,
            ["accounts", "folders", "search", "unread", "read", "check"]
        );
    }
}
