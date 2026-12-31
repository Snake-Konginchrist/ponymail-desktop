//! 只在本机投递。任务包含附件快照，之后移动或删除原文件不会改变待发邮件。
use crate::{db::*, model::Draft, secret, smtp};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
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
pub async fn save_draft(app: AppHandle, draft: Option<Draft>) -> Reply<()> {
    work(app, move |db| {
        if let Some(draft) = draft {
            db.execute(
                "REPLACE INTO draft VALUES(1,?,?)",
                params![draft.account_id, encode(&draft)?],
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
pub async fn send(app: AppHandle, draft: Draft, when: Option<i64>) -> Reply<()> {
    work(app, move |mut db| {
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
            tx.execute("DELETE FROM draft WHERE account=?", [id])
                .map_err(db_error)?;
            tx.commit().map_err(db_error)
        } else {
            smtp::send(&a, &secret::load(&a)?, &draft)?;
            // SMTP 已受理，不应因为清理本地草稿失败让用户误以为需要重发。
            let _ = db.execute("DELETE FROM draft WHERE account=?", [id]);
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

fn claim(db: &Connection) -> Reply<Option<(String, String)>> {
    // 通过单条 UPDATE 抢占任务；取消与投递竞争时，只有先落库的操作可以生效。
    db.query_row(
        "UPDATE outbox SET status='sending' WHERE id=(
        SELECT id FROM outbox WHERE due<=? AND status='pending' ORDER BY due LIMIT 1
        ) AND status='pending' RETURNING id,content",
        [now()],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .optional()
    .map_err(db_error)
}

fn tick(db: &Connection) -> Reply<bool> {
    let Some((id, json)) = claim(db)? else {
        return Ok(false);
    };
    let result = decode::<Draft>(&json).and_then(|draft| {
        let account = profile(db, &draft.account_id)?;
        smtp::send(&account, &secret::load(&account)?, &draft)
    });
    // 断网可能发生在服务器接受 DATA 之后。无法确认时留给用户核对，避免盲目重发。
    match result {
        Ok(()) => db.execute("DELETE FROM outbox WHERE id=?", [id]),
        Err(_) => db.execute("UPDATE outbox SET status='uncertain' WHERE id=?", [id]),
    }
    .map_err(db_error)?;
    Ok(true)
}

pub fn start(store: Store) -> Reply<()> {
    store
        .open()?
        .execute(
            "UPDATE outbox SET status='uncertain' WHERE status='sending'",
            [],
        )
        .map_err(db_error)?;
    std::thread::spawn(move || {
        loop {
            if !store.open().and_then(|db| tick(&db)).unwrap_or(false) {
                std::thread::sleep(Duration::from_secs(5));
            }
        }
    });
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_due_jobs_can_be_claimed_once() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE outbox(id TEXT,content TEXT,due INTEGER,status TEXT);
        INSERT INTO outbox VALUES ('later','',9999999999999,'pending'),('due','',0,'pending');",
        )
        .unwrap();
        assert_eq!(claim(&db).unwrap().unwrap().0, "due");
        assert!(claim(&db).unwrap().is_none());
    }
}
