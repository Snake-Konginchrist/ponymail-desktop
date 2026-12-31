use crate::{
    db::*,
    imap_client,
    model::{Account, Folder, Proxy},
    proxy,
    secret::{self, Secret},
    smtp,
};
use rusqlite::params;
use tauri::AppHandle;
use uuid::Uuid;

#[tauri::command]
pub async fn accounts(app: AppHandle) -> Reply<Vec<Account>> {
    work(app, |db| list(&db)).await
}

/// 界面显示全部邮箱，不受外部读取授权限制。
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
pub async fn save_account(
    app: AppHandle,
    mut account: Account,
    password: String,
    proxy_password: String,
) -> Reply<()> {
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
        let before = old.as_ref().map(|a| &a.proxy);
        let secret = Secret {
            password: password.clone(),
            proxy: proxy_secret(before, &account, &proxy_password)?,
        };
        if !password.is_empty() {
            imap_client::verify(&account, &secret)?;
            smtp::verify(&account, &secret)?;
        } else if route_changed(before, &account.proxy) || !secret.proxy.is_empty() {
            // 只改代理时沿用已保存的邮箱密码。加密在本机与邮箱服务器之间完成，代理拿不到它。
            let password = crate::db::password(&account.id)?;
            let secret = Secret { password, ..secret };
            imap_client::verify(&account, &secret)?;
            smtp::verify(&account, &secret)?;
        }
        let tx = db.transaction().map_err(db_error)?;
        if !adding && changed {
            // 更换邮箱来源后旧 UID 无效，禁止对新服务器沿用旧缓存或旧投递队列。
            guard_jobs(&tx, &account.id)?;
            crate::readonly::permissions::set(&tx, &account.id, false)?;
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
        if !account.proxy.user.is_empty() && !proxy_password.is_empty() {
            secret::save_proxy(&account.id, &proxy_password)?;
        } else if !before.is_some_and(|p| p.same_target(&account.proxy)) {
            secret::remove_proxy(&account.id)?;
        }
        if !password.is_empty() {
            let entry = credential(&account.id)?;
            entry
                .set_password(&password)
                .map_err(|_| "系统凭据保存失败")?;
            if let Err(e) = tx.commit() {
                if adding {
                    let _ = entry.delete_credential();
                    let _ = secret::remove_proxy(&account.id);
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

/// 决定本次使用的代理密码。地址或用户名改变后必须重新输入，
/// 否则已保存的密码会被发送给另一台代理服务器。
fn proxy_secret(before: Option<&Proxy>, account: &Account, typed: &str) -> Reply<String> {
    if account.proxy.enabled {
        proxy::check(&account.proxy)?;
    }
    if !account.proxy.needs_password() {
        return Ok(String::new());
    }
    if !typed.is_empty() {
        return Ok(typed.into());
    }
    if before.is_some_and(|p| p.same_target(&account.proxy)) {
        return secret::proxy(&account.id);
    }
    Err("请输入代理密码。修改代理地址或用户名后需要重新输入".into())
}

/// 实际连接路径是否改变。代理一直关闭时，修改其中的地址不影响连接。
fn route_changed(before: Option<&Proxy>, after: &Proxy) -> bool {
    match before.filter(|p| p.enabled) {
        Some(before) => before != after,
        None => after.enabled,
    }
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
        secret::remove_proxy(&id)?;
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
        let account = profile(&db, &id)?;
        imap_client::folders(&account, &secret::load(&account)?)
    })
    .await
}

#[tauri::command]
pub async fn watch_inbox(app: AppHandle, id: String) -> Reply<bool> {
    work(app, move |db| {
        let account = profile(&db, &id)?;
        let secret = secret::load(&account)?;
        // IDLE 最多等待十五分钟，不应在等待期间占用 SQLite 文件句柄。
        drop(db);
        imap_client::wait_for_change(&account, &secret)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    fn account(enabled: bool, host: &str, user: &str) -> Account {
        let json = serde_json::json!({
            "id": "x", "email": "a@example.org", "login": "a", "name": "", "imapHost": "i",
            "imapPort": 993, "imapTls": true, "smtpHost": "s", "smtpPort": 465, "smtpTls": true,
            "signature": "", "color": "",
            "proxy": { "enabled": enabled, "kind": "http", "host": host, "port": 8080, "user": user }
        });
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn accounts_saved_before_proxies_connect_directly() {
        let mut json = serde_json::to_value(account(true, "p", "u")).unwrap();
        json.as_object_mut().unwrap().remove("proxy");
        let old: Account = serde_json::from_value(json).unwrap();
        assert!(!old.proxy.enabled);
    }

    #[test]
    fn a_new_proxy_never_receives_the_saved_password() {
        let before = account(true, "old", "u").proxy;
        for after in [account(true, "new", "u"), account(true, "old", "other")] {
            assert!(proxy_secret(Some(&before), &after, "").is_err());
            assert_eq!(
                proxy_secret(Some(&before), &after, "typed").unwrap(),
                "typed"
            );
        }
        assert!(proxy_secret(None, &account(true, "p", "u"), "").is_err());
        // 不需要密码的情况不读取系统凭据。
        assert_eq!(proxy_secret(None, &account(true, "p", ""), "").unwrap(), "");
        assert_eq!(
            proxy_secret(None, &account(false, "", "u"), "").unwrap(),
            ""
        );
        assert!(proxy_secret(None, &account(true, "", ""), "").is_err());
    }

    #[test]
    fn only_a_changed_route_is_verified_again() {
        let (on, off) = (account(true, "p", "").proxy, account(false, "p", "").proxy);
        assert!(route_changed(Some(&off), &on) && route_changed(Some(&on), &off));
        assert!(route_changed(Some(&on), &account(true, "q", "").proxy));
        assert!(route_changed(None, &on));
        assert!(!route_changed(Some(&on), &on) && !route_changed(None, &off));
        assert!(!route_changed(Some(&off), &account(false, "q", "").proxy));
    }
}
