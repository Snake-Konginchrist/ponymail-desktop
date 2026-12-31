// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
    // 带子命令时不创建窗口。命令和界面共用一个程序，系统凭据的访问授权
    // 才不必为另一个可执行文件重复设置。
    if ponymail_desktop_lib::cli::requested() {
        ponymail_desktop_lib::cli::run()
    } else {
        ponymail_desktop_lib::run()
    }
}
