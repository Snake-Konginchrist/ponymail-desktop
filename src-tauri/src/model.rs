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
    /// 旧版本保存的账户没有这一项，按不使用代理处理。
    #[serde(default)]
    pub proxy: Proxy,
}

/// 每个账户独立的代理。收信始终使用，发信可以单独关闭。关闭时保留已填写的地址，方便再次启用。
/// 代理密码保存在系统凭据中，不属于这里。
#[derive(Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Proxy {
    pub enabled: bool,
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    pub user: String,
    /// 发信是否也走这个代理。部分代理禁止发信端口，需要允许用户单独直连。
    pub smtp: bool,
}

impl Default for Proxy {
    fn default() -> Self {
        Self {
            enabled: false,
            kind: ProxyKind::default(),
            host: String::new(),
            port: 0,
            user: String::new(),
            smtp: true,
        }
    }
}

#[derive(Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ProxyKind {
    Http,
    #[default]
    Socks5,
}

impl Proxy {
    pub fn needs_password(&self) -> bool {
        self.enabled && !self.user.is_empty()
    }

    /// 代理密码只属于这个地址和用户名，任何一项改变后都不能沿用。
    pub fn same_target(&self, other: &Self) -> bool {
        self.kind == other.kind
            && self.host == other.host
            && self.port == other.port
            && self.user == other.user
    }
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
