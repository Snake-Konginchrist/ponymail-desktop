mod accounts;
pub mod cli;
mod db;
mod imap_client;
mod inbox;
mod mcp;
mod mime;
mod model;
mod outbox;
mod proxy;
mod readonly;
#[cfg(target_os = "macos")]
mod relaunch;
mod secret;
mod service;
#[cfg(target_os = "macos")]
mod shortcut;
mod smtp;
mod update;
mod window;

use tauri::{AppHandle, Manager};
use tauri_plugin_notification::NotificationExt;

/// 通知只展示未读计数提示，锁屏不显示主题和发件人。
#[tauri::command]
fn notify(app: AppHandle, title: String) -> Result<(), String> {
    app.notification()
        .builder()
        .title("Pony Mail")
        .body(title)
        .show()
        .map_err(|_| "无法显示系统通知，请检查通知权限".into())
}

/// 应用标识决定数据目录，界面、MCP 和命令行必须读取同一份配置。
fn context() -> tauri::Context {
    tauri::generate_context!()
}

/// 不启动界面时使用的数据目录，规则和 Tauri 的 app_local_data_dir 一致。
fn data_dir() -> Result<std::path::PathBuf, String> {
    let dir = dirs::data_local_dir().ok_or("无法确定本机应用数据目录")?;
    Ok(dir.join(&context().config().identifier))
}

pub fn run() {
    let builder = tauri::Builder::default();
    #[cfg(target_os = "macos")]
    let builder = builder.menu(shortcut::menu).on_menu_event(shortcut::handle);
    builder
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let dir = app.path().app_local_data_dir()?;
            std::fs::create_dir_all(&dir)?;
            let store = db::Store::within(dir);
            store.init().map_err(std::io::Error::other)?;
            outbox::start(store.clone()).map_err(std::io::Error::other)?;
            app.manage(store);
            app.manage(update::Pending::default());
            // 页面一加载就会调用原生命令，窗口必须在数据就绪之后创建。
            window::create(app)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            readonly::permissions::readonly_permissions,
            readonly::permissions::set_readonly_permission,
            accounts::accounts,
            accounts::save_account,
            accounts::remove_account,
            accounts::folders,
            accounts::watch_inbox,
            inbox::cached,
            inbox::sync,
            inbox::apply,
            inbox::detail,
            inbox::attachment,
            inbox::images,
            inbox::clear_cache,
            outbox::load_draft,
            outbox::save_draft,
            outbox::send,
            outbox::jobs,
            outbox::cancel,
            notify,
            update::check_update,
            update::install_update
        ])
        .run(context())
        .expect("无法启动 Pony Mail");
}
