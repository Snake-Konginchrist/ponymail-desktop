//! 只在本机投递。任务包含附件快照，之后移动或删除原文件不会改变待发邮件。
mod state;
use crate::{db::*, model::Draft, secret, smtp};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use state::*;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tauri::AppHandle;
use uuid::Uuid;

pub fn now() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_millis() as i64
}

#[tauri::command]
pub async fn load_draft(app: AppHandle) -> Reply<Option<Draft>> {
    work(app, |db| {
        let json: Option<String> = db
            .query_row("SELECT content FROM draft WHERE id=1", [], |r| r.get(0))
            .optional()
            .map_err(db_error)?;
        json.as_deref().map(decode).transpose()
    })
    .await
}

#[tauri::command]
pub async fn save_draft(app: AppHandle, draft: Option<Snapshot>) -> Reply<()> {
    work(app, move |db| {
        if let Some(draft) = draft {
            db.execute(
                "REPLACE INTO draft VALUES(1,?,?)",
                params![draft.draft.account_id, encode(&draft)?],
            )
            .map_err(db_error)?;
        } else {
            db.execute("DELETE FROM draft", []).map_err(db_error)?;
        }
        Ok(())
    })
    .await
}

#[tauri::command]
pub async fn send(app: AppHandle, draft: Snapshot, when: Option<i64>) -> Reply<()> {
    work(app, move |mut db| {
        let Snapshot { draft, revision } = draft;
        let id = &draft.account_id;
        let a = profile(&db, id)?;
        if let Some(due) = when {
            smtp::validate(&a, &draft)?;
            if due <= now() {
                return Err("请选择未来的发送时间".into());
            }
            // 入队和清草稿同时提交；二者之间崩溃不会留下两份可发送的草稿。
            let tx = db.transaction().map_err(db_error)?;
            tx.execute(
                "INSERT INTO outbox VALUES(?,?,?,?,?,'pending')",
                params![
                    Uuid::new_v4().to_string(),
                    id,
                    due,
                    draft.subject,
                    encode(&draft)?
                ],
            )
            .map_err(db_error)?;
            clear(&tx, id, &revision).map_err(db_error)?;
            tx.commit().map_err(db_error)
        } else {
            smtp::send(&a, &secret::load(&a)?, &draft).map_err(smtp::Failure::message)?;
            // SMTP 已受理，不应因为清理本地草稿失败让用户误以为需要重发。
            let _ = clear(&db, id, &revision);
            Ok(())
        }
    })
    .await
}

#[derive(Serialize)]
pub struct Job {
    id: String,
    email: String,
    subject: String,
    due: i64,
    status: String,
}

#[tauri::command]
pub async fn jobs(app: AppHandle) -> Reply<Vec<Job>> {
    work(app,|db|{
        let mut stmt=db.prepare("SELECT o.id,a.email,o.subject,o.due,o.status FROM outbox o JOIN accounts a ON a.id=o.account ORDER BY due").map_err(db_error)?;
        stmt.query_map([],|r|Ok(Job{id:r.get(0)?,email:r.get(1)?,subject:r.get(2)?,due:r.get(3)?,status:r.get(4)?}))
            .map_err(db_error)?.collect::<Result<Vec<_>,_>>().map_err(db_error)
    }).await
}

#[tauri::command]
pub async fn cancel(app: AppHandle, id: String) -> Reply<()> {
    work(app, move |db| {
        if db
            .execute("DELETE FROM outbox WHERE id=? AND status!='sending'", [id])
            .map_err(db_error)?
            == 0
        {
            return Err("任务已发送或正在发送，不能取消".into());
        }
        Ok(())
    })
    .await
}

fn tick(db: &mut Connection) -> Reply<bool> {
    let Some((id, json, previous)) = claim(db, now())? else {
        return Ok(false);
    };
    let result = decode::<Draft>(&json)
        .map_err(smtp::Failure::Local)
        .and_then(|draft| {
            let account = profile(db, &draft.account_id)?;
            smtp::send(&account, &secret::load(&account)?, &draft)
        });
    finish(db, &id, &previous, result, now())?;
    Ok(true)
}

pub fn start(store: Store) -> Reply<()> {
    recover(&store.open()?)?;
    std::thread::spawn(move || {
        loop {
            if !store
                .open()
                .and_then(|mut db| tick(&mut db))
                .unwrap_or(false)
            {
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests;
