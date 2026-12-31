//! 每个阻塞任务单独打开连接。网络等待期间不持有 SQLite 写事务，避免一个慢邮箱卡住其他账户。
use crate::model::Account;
use rusqlite::Connection;
use serde::{Serialize, de::DeserializeOwned};
use std::{path::PathBuf, time::Duration};
use tauri::{AppHandle, Manager};

pub type Reply<T> = Result<T, String>;
#[derive(Clone)]
pub struct Store(pub PathBuf);

pub fn db_error(_: rusqlite::Error) -> String {
    "无法访问本地邮件数据库，请检查磁盘空间和权限".into()
}

pub fn encode<T: Serialize>(value: &T) -> Reply<String> {
    serde_json::to_string(value).map_err(|_| "邮件数据无法序列化".into())
}
pub fn decode<T: DeserializeOwned>(value: &str) -> Reply<T> {
    serde_json::from_str(value).map_err(|_| "本地数据格式不正确".into())
}

impl Store {
    pub fn within(dir: PathBuf) -> Self {
        Self(dir.join("ponymail.sqlite3"))
    }
    pub fn open(&self) -> Reply<Connection> {
        let db = Connection::open(&self.0).map_err(db_error)?;
        db.busy_timeout(Duration::from_secs(5)).map_err(db_error)?;
        db.execute_batch("PRAGMA foreign_keys=ON; PRAGMA secure_delete=ON;")
            .map_err(db_error)?;
        Ok(db)
    }
    pub fn init(&self) -> Reply<()> {
        // SQLite 的主键不复用。即便刷新导致服务器重新分配 UID，旧页面也不能指向另一封邮件。
        self.open()?
            .execute_batch(
                "
        PRAGMA journal_mode=WAL;
        CREATE TABLE IF NOT EXISTS accounts(
          id TEXT PRIMARY KEY,email TEXT UNIQUE COLLATE NOCASE NOT NULL,profile TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS readonly_grants(
          account TEXT PRIMARY KEY NOT NULL REFERENCES accounts(id) ON DELETE CASCADE
        );
        CREATE TABLE IF NOT EXISTS mail(
          id INTEGER PRIMARY KEY AUTOINCREMENT,
          account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
          folder TEXT NOT NULL,validity INTEGER NOT NULL,uid INTEGER NOT NULL,
          date INTEGER NOT NULL,summary TEXT NOT NULL,raw BLOB NOT NULL,
          UNIQUE(account,folder,validity,uid)
        );
        CREATE INDEX IF NOT EXISTS recent ON mail(account,folder,date DESC);
        CREATE TABLE IF NOT EXISTS draft(
          id INTEGER PRIMARY KEY CHECK(id=1),account TEXT REFERENCES accounts(id) ON DELETE CASCADE,
          content TEXT NOT NULL
        );
        CREATE TABLE IF NOT EXISTS outbox(
          id TEXT PRIMARY KEY,account TEXT NOT NULL REFERENCES accounts(id) ON DELETE CASCADE,
          due INTEGER NOT NULL,subject TEXT NOT NULL,content TEXT NOT NULL,status TEXT NOT NULL
        );
        ",
            )
            .map_err(db_error)
    }
}

pub fn profile(db: &Connection, id: &str) -> Reply<Account> {
    let json: String = db
        .query_row("SELECT profile FROM accounts WHERE id=?", [id], |r| {
            r.get(0)
        })
        .map_err(|_| "找不到邮箱账户，请重新打开账户设置")?;
    decode(&json)
}

pub fn credential(id: &str) -> Reply<keyring::Entry> {
    keyring::Entry::new("cn.skstudio.ponymail", id).map_err(|_| "无法访问系统凭据管理器".into())
}
pub fn password(id: &str) -> Reply<String> {
    credential(id)?
        .get_password()
        .map_err(|_| "无法读取登录凭据，请在账户设置中重新输入".into())
}

/// Tauri 命令只做参数转换。SQLite、系统钥匙串和同步协议库都在阻塞池内运行。
pub async fn work<T: Send + 'static>(
    app: AppHandle,
    task: impl FnOnce(Connection) -> Reply<T> + Send + 'static,
) -> Reply<T> {
    let store = app.state::<Store>().inner().clone();
    tauri::async_runtime::spawn_blocking(move || task(store.open()?))
        .await
        .map_err(|_| "本地邮件任务异常结束".to_owned())?
}
