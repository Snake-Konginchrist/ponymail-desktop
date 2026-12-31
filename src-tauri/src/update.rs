//! 应用自身的更新。安装包及其版本必须通过内置公钥的签名校验。
use crate::{
    db::{Reply, db_error, work},
    service,
};
use std::time::Duration;
use tauri::{AppHandle, State, async_runtime::Mutex};
use tauri_plugin_updater::{Error, Update, UpdaterExt};

/// 检查和安装共用互斥锁，避免并发命令替换正在安装的版本。
#[derive(Default)]
pub struct Pending(Mutex<Option<Update>>);

const BUSY: &str = "正在处理更新，请稍后再试";
const INSTALL_FAILED: &str = "更新安装失败，请到发布页面手动下载";

#[tauri::command]
pub async fn check_update(app: AppHandle, pending: State<'_, Pending>) -> Reply<Option<String>> {
    let mut slot = pending.0.try_lock().map_err(|_| BUSY)?;
    *slot = None;
    let failed = |_| "无法检查更新，请稍后再试".to_owned();
    let updater = app
        .updater_builder()
        .timeout(Duration::from_secs(30))
        .build()
        .map_err(failed)?;
    let Some(release) = updater.check().await.map_err(failed)? else {
        return Ok(None);
    };
    // 用插件的严格恢复路径解析同一份清单，拒绝不含签名版本号的旧包。
    let mut update = updater
        .restore_update(release.raw_json)
        .map_err(failed)?
        .ok_or_else(|| "更新信息无效".to_owned())?;
    if update.signature.trim().is_empty() || update.download_url.scheme() != "https" {
        return Err("更新信息无效".into());
    }
    update.timeout = Some(Duration::from_secs(600));
    let version = update.version.clone();
    *slot = Some(update);
    Ok(Some(version))
}

fn download_error(error: Error) -> String {
    match error {
        Error::Minisign(_)
        | Error::Base64(_)
        | Error::SignatureUtf8(_)
        | Error::SignedVersionMismatch { .. }
        | Error::MissingSignedVersion => "更新包签名或版本校验失败，已取消安装",
        _ => "更新下载失败，请稍后再试",
    }
    .into()
}

fn install_with_recovery(
    running: bool,
    install: impl FnOnce() -> Reply<()>,
    resume: impl FnOnce() -> Reply<String>,
) -> Reply<()> {
    if let Err(error) = install() {
        if running && resume().is_err() {
            return Err(format!("{error}；后台服务未能恢复，请手动启动"));
        }
        return Err(error);
    }
    Ok(())
}

#[tauri::command]
pub async fn install_update(app: AppHandle, pending: State<'_, Pending>) -> Reply<()> {
    let mut slot = pending.0.try_lock().map_err(|_| BUSY)?;
    let update = slot.take().ok_or("请先检查更新")?;
    // 插件下载返回前已完成验签，安装时还会复验。失败时不触碰后台服务。
    let package = update
        .download(|_, _| {}, || {})
        .await
        .map_err(download_error)?;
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
    // 替换应用包后，旧进程可能已无法定位自身。
    #[cfg(target_os = "macos")]
    let bundle = crate::relaunch::current_bundle();
    tauri::async_runtime::spawn_blocking(move || {
        let running = service::status()?.running;
        service::pause()?;
        install_with_recovery(
            running,
            || update.install(package).map_err(|_| INSTALL_FAILED.into()),
            service::start,
        )
    })
    .await
    .map_err(|_| INSTALL_FAILED)??;
    #[cfg(target_os = "macos")]
    if let Some(bundle) = bundle {
        match crate::relaunch::after_exit(&bundle) {
            Ok(()) => {
                app.exit(0);
                return Ok(());
            }
            Err(error) => eprintln!("无法安排重新打开应用：{error}"),
        }
    }
    app.restart()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_unsigned_versions_and_malformed_signatures() {
        for error in [
            Error::MissingSignedVersion,
            Error::SignatureUtf8(String::new()),
        ] {
            assert!(download_error(error).contains("校验失败"));
        }
    }

    #[test]
    fn only_resume_after_failed_install_if_previously_running() {
        for running in [false, true] {
            let mut resumed = false;
            let result = install_with_recovery(
                running,
                || Err("失败".into()),
                || {
                    resumed = true;
                    Ok(String::new())
                },
            );
            assert_eq!(result.unwrap_err(), "失败");
            assert_eq!(resumed, running);
        }
        assert!(install_with_recovery(true, || Ok(()), || panic!()).is_ok());
        let failure = install_with_recovery(true, || Err("失败".into()), || Err(String::new()));
        assert!(failure.unwrap_err().contains("未能恢复"));
    }
}
