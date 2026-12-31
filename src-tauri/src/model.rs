//! IPC 与本地缓存共用数据结构。账户结构绝不包含密码，密码只作为验证命令的独立参数。
use serde::{Deserialize, Serialize};

#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Account {
    pub id: String,
    pub email: String,
    pub login: String,
    pub name: String,
    pub imap_host: String,
    pub imap_port: u16,
    pub imap_tls: bool,
    pub smtp_host: String,
    pub smtp_port: u16,
    pub smtp_tls: bool,
    pub signature: String,
    pub color: String,
}

#[derive(Serialize, Deserialize)]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub kind: String,
    pub unread: u32,
}

/// UID 只有在特定账户、文件夹、UIDVALIDITY 组合中才唯一。
pub struct RawMail {
    pub uid: u32,
    pub read: bool,
    pub starred: bool,
    pub bytes: Vec<u8>,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Summary {
    pub id: i64,
    pub account_id: String,
    pub folder: String,
    pub sender: String,
    pub address: String,
    pub subject: String,
    pub preview: String,
    pub date: i64,
    pub read: bool,
    pub starred: bool,
    pub attachments: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Detail {
    pub message_id: Option<String>,
    pub reply_to: String,
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub text: String,
    pub html: String,
    pub files: Vec<String>,
}

#[derive(Serialize, Deserialize)]
pub struct FileData {
    pub name: String,
    pub mime: String,
    pub data: String,
}

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Draft {
    pub account_id: String,
    pub to: String,
    pub cc: String,
    pub bcc: String,
    pub subject: String,
    pub text: String,
    pub html: String,
    pub files: Vec<FileData>,
    pub reply_id: Option<String>,
}
