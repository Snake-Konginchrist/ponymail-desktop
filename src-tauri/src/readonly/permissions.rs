//! 外部读取只认显式授权。界面查询不返回登录配置，服务不缓存授权。
use crate::{
    db::{Reply, db_error, decode, work},
    model::Account,
};
use rusqlite::Connection;
use serde::Serialize;
use tauri::AppHandle;

#[derive(Serialize)]
pub struct Permission {
    id: String,
    email: String,
    enabled: bool,
}

#[tauri::command]
pub async fn readonly_permissions(app: AppHandle) -> Reply<Vec<Permission>> {
    work(app, |db| {
        let mut stmt = db
            .prepare(
                "SELECT a.id,a.email,g.account IS NOT NULL FROM accounts a
                 LEFT JOIN readonly_grants g ON g.account=a.id ORDER BY a.rowid",
            )
            .map_err(db_error)?;
        stmt.query_map([], |row| {
            Ok(Permission {
                id: row.get(0)?,
                email: row.get(1)?,
                enabled: row.get(2)?,
            })
        })
        .map_err(db_error)?
        .collect::<Result<_, _>>()
        .map_err(db_error)
    })
    .await
}

#[tauri::command]
pub async fn set_readonly_permission(app: AppHandle, id: String, enabled: bool) -> Reply<()> {
    work(app, move |db| set(&db, &id, enabled)).await
}

pub(crate) fn set(db: &Connection, id: &str, enabled: bool) -> Reply<()> {
    let sql = if enabled {
        "INSERT INTO readonly_grants(account) VALUES(?) ON CONFLICT(account) DO NOTHING"
    } else {
        "DELETE FROM readonly_grants WHERE account=?"
    };
    db.execute(sql, [id]).map_err(db_error)?;
    Ok(())
}

pub(super) fn allowed(db: &Connection) -> Reply<Vec<Account>> {
    // 旧版数据库在首次启动新版界面前没有授权表，一律视为未授权。
    let initialized: bool = db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name='readonly_grants')",
        [],
        |row| row.get(0),
    ).map_err(db_error)?;
    if !initialized {
        return Ok(Vec::new());
    }
    let mut stmt = db
        .prepare(
            "SELECT a.id,a.profile FROM accounts a
             JOIN readonly_grants g ON g.account=a.id ORDER BY a.rowid",
        )
        .map_err(db_error)?;
    let mut rows = stmt.query([]).map_err(db_error)?;
    let mut accounts = Vec::new();
    while let Some(row) = rows.next().map_err(db_error)? {
        let account: Account = decode(&row.get::<_, String>(1).map_err(db_error)?)?;
        if account.id != row.get::<_, String>(0).map_err(db_error)? {
            return Err("邮箱配置与授权不一致".into());
        }
        accounts.push(account);
    }
    Ok(accounts)
}
