use crate::{
    db::*,
    imap_client,
    model::{Account, Folder},
    smtp,
};
use rusqlite::params;
use tauri::AppHandle;
use uuid::Uuid;

#[tauri::command]
pub async fn accounts(app: AppHandle) -> Reply<Vec<Account>> {
    work(app, |db| list(&db)).await
}

/// 全部已接入的邮箱。界面和 MCP 使用同一份配置。
pub fn list(db: &rusqlite::Connection) -> Reply<Vec<Account>> {
    let mut stmt = db
        .prepare("SELECT profile FROM accounts ORDER BY rowid")
        .map_err(db_error)?;
    stmt.query_map([], |r| r.get::<_, String>(0))
        .map_err(db_error)?
        .map(|s| decode(&s.map_err(db_error)?))
        .collect()
}

// 业务操作都从本地已验证的配置查找服务器，不允许前端把已保存的密码转发到新主机。
fn same_connection(a: &Account, b: &Account) -> bool {
    a.email == b.email
        && a.login == b.login
        && a.imap_host == b.imap_host
        && a.imap_port == b.imap_port
        && a.imap_tls == b.imap_tls
        && a.smtp_host == b.smtp_host
        && a.smtp_port == b.smtp_port
        && a.smtp_tls == b.smtp_tls
}

#[tauri::command]
pub async fn save_account(app: AppHandle, mut account: Account, password: String) -> Reply<()> {
    work(app, move |mut db| {
        if account.login.trim().is_empty() {
            account.login = account.email.clone();
        }
        let adding = account.id.is_empty();
        let old = if adding {
            account.id = Uuid::new_v4().to_string();
            None
        } else {
            Some(profile(&db, &account.id)?)
        };
        let changed = old.as_ref().is_none_or(|a| !same_connection(a, &account));
        if changed && password.is_empty() {
            return Err("修改服务器或登录信息时请重新输入密码".into());
        }
        if !password.is_empty() {
            imap_client::verify(&account, &password)?;
            smtp::verify(&account, &password)?;
        }
        let tx = db.transaction().map_err(db_error)?;
        if !adding && changed {
            // 更换邮箱来源后旧 UID 无效，禁止对新服务器沿用旧缓存或旧投递队列。
            guard_jobs(&tx, &account.id)?;
            tx.execute("DELETE FROM mail WHERE account=?", [&account.id])
                .map_err(db_error)?;
        }
        let json = encode(&account)?;
        let sql = if adding {
            "INSERT INTO accounts(email,profile,id) VALUES(?,?,?)"
        } else {
            "UPDATE accounts SET email=?,profile=? WHERE id=?"
        };
        if tx
            .execute(sql, params![account.email, json, account.id])
            .map_err(|_| "无法保存账户，请检查邮箱是否已添加")?
            != 1
        {
            return Err("账户已移除".into());
        }
        if !password.is_empty() {
            let entry = credential(&account.id)?;
            entry
                .set_password(&password)
                .map_err(|_| "系统凭据保存失败")?;
            if let Err(e) = tx.commit() {
                if adding {
                    let _ = entry.delete_credential();
                }
                return Err(db_error(e));
            }
            Ok(())
        } else {
            tx.commit().map_err(db_error)
        }
    })
    .await
}

fn guard_jobs(db: &rusqlite::Connection, id: &str) -> Reply<()> {
    let n: i64 = db
        .query_row("SELECT COUNT(*) FROM outbox WHERE account=?", [id], |r| {
            r.get(0)
        })
        .map_err(db_error)?;
    if n > 0 {
        return Err("请先处理此账户的定时发件任务".into());
    }
    Ok(())
}

#[tauri::command]
pub async fn remove_account(app: AppHandle, id: String) -> Reply<()> {
    work(app, move |mut db| {
        let tx = db.transaction().map_err(db_error)?;
        profile(&tx, &id)?;
        guard_jobs(&tx, &id)?;
        tx.execute("DELETE FROM accounts WHERE id=?", [&id])
            .map_err(db_error)?;
        match credential(&id)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => tx.commit().map_err(db_error),
            Err(_) => Err("无法从系统凭据管理器移除密码".into()),
        }
    })
    .await
}

#[tauri::command]
pub async fn folders(app: AppHandle, id: String) -> Reply<Vec<Folder>> {
    work(app, move |db| {
        imap_client::folders(&profile(&db, &id)?, &password(&id)?)
    })
    .await
}

#[tauri::command]
pub async fn watch_inbox(app: AppHandle, id: String) -> Reply<bool> {
    work(app, move |db| {
        let account = profile(&db, &id)?;
        let secret = password(&id)?;
        // IDLE 最多等待十五分钟，不应在等待期间占用 SQLite 文件句柄。
        drop(db);
        imap_client::wait_for_change(&account, &secret)
    })
    .await
}
