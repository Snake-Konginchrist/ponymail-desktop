mod cache;
use crate::{
    db::*,
    imap_client, mime,
    model::{Detail, RawMail, Summary},
    secret,
};
use rusqlite::{Connection, params};
use std::collections::{BTreeMap, HashMap};
use tauri::AppHandle;

#[tauri::command]
pub async fn cached(
    app: AppHandle,
    id: String,
    folder: String,
    query: String,
) -> Reply<Vec<Summary>> {
    work(app,move|db|{
        // 仅读取摘要；附件和正文留在原始 MIME 中，打开时按需解码。
        let mut stmt=db.prepare("SELECT id,summary FROM mail WHERE account=? AND folder=?
             AND instr(lower(json_extract(summary,'$.subject')||' '||json_extract(summary,'$.sender')||' '||
             json_extract(summary,'$.address')),lower(?))>0 ORDER BY date DESC LIMIT 100").map_err(db_error)?;
        let rows=stmt.query_map(params![id,folder,query],|r|Ok((r.get::<_,i64>(0)?,r.get::<_,String>(1)?))).map_err(db_error)?;
        rows.map(|row|{
            let (id,json)=row.map_err(db_error)?;
            let mut mail:Summary=decode(&json)?;
            mail.id=id;
            Ok(mail)
        }).collect()
    }).await
}

#[tauri::command]
pub async fn sync(
    app: AppHandle,
    id: String,
    folder: String,
    query: String,
    offset: u32,
) -> Reply<Vec<Summary>> {
    work(app, move |mut db| {
        let account = profile(&db, &id)?;
        let keys = cache::keys(&db, &id, &folder)?;
        let (validity, rows) = imap_client::fetch(
            &account,
            &secret::load(&account)?,
            &folder,
            &query,
            offset,
            &keys,
        )?;
        if encode(&profile(&db, &id)?)? != encode(&account)? {
            return Err("账户已变更，请刷新".into());
        }
        cache::merge(
            &mut db,
            &id,
            &folder,
            validity,
            rows,
            query.is_empty() && offset == 0,
        )
    })
    .await
}

fn raw(db: &Connection, id: i64) -> Reply<Vec<u8>> {
    db.query_row("SELECT raw FROM mail WHERE id=?", [id], |r| r.get(0))
        .map_err(|_| "邮件已移动或缓存已清理，请刷新".into())
}

#[tauri::command]
pub async fn detail(app: AppHandle, id: i64) -> Reply<Detail> {
    work(app, move |db| mime::detail(&raw(&db, id)?)).await
}
#[tauri::command]
pub async fn attachment(app: AppHandle, id: i64, index: usize, preview: bool) -> Reply<String> {
    work(app, move |db| {
        mime::attachment(&raw(&db, id)?, index, preview)
    })
    .await
}

#[tauri::command]
pub async fn images(app: AppHandle, id: i64) -> Reply<HashMap<String, String>> {
    work(app, move |db| mime::images(&raw(&db, id)?)).await
}

#[tauri::command]
pub async fn clear_cache(app: AppHandle) -> Reply<()> {
    // 收件缓存可从远程重新获取，草稿、待发邮件和账户必须保留。
    work(app, |db| {
        db.execute_batch("DELETE FROM mail; PRAGMA wal_checkpoint(TRUNCATE); VACUUM;")
            .map_err(db_error)
    })
    .await
}

type Groups = BTreeMap<(String, String, u32), Vec<(i64, u32)>>;
#[tauri::command]
pub async fn apply(
    app: AppHandle,
    ids: Vec<i64>,
    action: String,
    target: Option<String>,
) -> Reply<()> {
    work(app, move |mut db| {
        let mut groups = Groups::new();
        for id in ids {
            let (account, folder, validity, uid) = db
                .query_row(
                    "SELECT account,folder,validity,uid FROM mail WHERE id=?",
                    [id],
                    |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
                )
                .map_err(|_| "邮件已失效，请刷新")?;
            groups
                .entry((account, folder, validity))
                .or_default()
                .push((id, uid));
        }
        if action == "move" && groups.len() != 1 {
            return Err("请在同一个账户和文件夹内移动邮件".into());
        }
        for ((account, folder, validity), items) in groups {
            let uids: Vec<_> = items.iter().map(|item| item.1).collect();
            let profile = profile(&db, &account)?;
            imap_client::apply(
                &profile,
                &secret::load(&profile)?,
                &folder,
                validity,
                &uids,
                &action,
                target.as_deref(),
            )?;
            // 服务器确认后才更新本地。移动会分配新 UID，目标邮箱下一次同步时重新读取。
            let tx = db.transaction().map_err(db_error)?;
            for (id, _) in items {
                match action.as_str() {
                    "read" | "unread" | "star" | "unstar" => {
                        let path = if matches!(action.as_str(), "read" | "unread") {
                            "$.read"
                        } else {
                            "$.starred"
                        };
                        let flag = matches!(action.as_str(), "read" | "star");
                        tx.execute(
                            "UPDATE mail SET summary=json_set(summary,?,json(?)) WHERE id=?",
                            params![path, flag.to_string(), id],
                        )
                        .map_err(db_error)?;
                    }
                    _ => {
                        tx.execute("DELETE FROM mail WHERE id=?", [id])
                            .map_err(db_error)?;
                    }
                }
            }
            tx.commit().map_err(db_error)?;
        }
        Ok(())
    })
    .await
}
