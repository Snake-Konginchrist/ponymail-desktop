// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // mcp 子命令只使用标准输入输出，不创建窗口。与界面共用一个程序，
    // 系统凭据的访问授权才不必为另一个可执行文件重复设置。
    if std::env::args().nth(1).as_deref() == Some("mcp") {
        ponymail_desktop_lib::mcp::run()
    } else {
        ponymail_desktop_lib::run()
    }
}
