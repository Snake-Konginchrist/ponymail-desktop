//! 应用自身的更新。安装包必须通过内置公钥的签名校验才会安装。
use crate::{
    db::{Reply, db_error, work},
    service,
};
use std::sync::{Mutex, PoisonError};
use tauri::{AppHandle, State};
use tauri_plugin_updater::{Update, UpdaterExt};

/// 最近一次检查发现、尚未安装的更新。
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

/// 返回新版本号，已是最新时返回空。
#[tauri::command]
pub async fn check_update(app: AppHandle, pending: State<'_, Pending>) -> Reply<Option<String>> {
    let failed = |_| "无法检查更新，请稍后再试".to_owned();
    let update = app
        .updater()
        .map_err(failed)?
        .check()
        .await
        .map_err(failed)?;
    let version = update.as_ref().map(|update| update.version.clone());
    *pending.0.lock().unwrap_or_else(PoisonError::into_inner) = update;
    Ok(version)
}

/// 下载、安装并重新启动。先下载再停止后台服务，让 Agent 中断的时间尽量短。
#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, Pending>) -> Reply<()> {
    let update = pending
        .0
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .clone()
        .ok_or("请先检查更新")?;
    let package = update
        .download(|_, _| {}, || {})
        .await
        .map_err(|_| "更新下载失败，请稍后再试")?;
    // 投递中途退出会让邮件的发送结果无法确认。
    let sending = work(app.clone(), |db| {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM outbox WHERE status='sending')",
            [],
            |row| row.get::<_, bool>(0),
        )
        .map_err(db_error)
    })
    .await?;
    if sending {
        return Err("正在发送邮件，请稍后再更新".into());
    }
    tauri::async_runtime::spawn_blocking(move || {
        // Windows 不能覆盖正在运行的程序，安装前必须停止后台服务。
        service::pause()?;
        update
            .install(package)
            .map_err(|_| "更新安装失败，请到发布页面手动下载".to_owned())
    })
    .await
    .map_err(|_| "更新安装失败，请到发布页面手动下载")??;
    #[cfg(target_os = "macos")]
    match crate::relaunch::after_exit() {
        Ok(true) => {
            app.exit(0);
            return Ok(());
        }
        Ok(false) => {}
        Err(error) => eprintln!("无法安排重新打开应用：{error}"),
    }
    app.restart()
}
