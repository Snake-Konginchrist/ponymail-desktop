//! 工具的输入和输出。字段注释会进入 JSON Schema，供 Agent 理解参数。
//! 输出类型逐项列出，不直接序列化账户配置，避免带出服务器或登录信息。
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize, JsonSchema)]
pub struct FolderInput {
    /// 邮箱的 account_id 或完整邮箱地址。留空表示全部已授权邮箱。
    #[serde(default)]
    pub account: Option<String>,
}

#[derive(Default, Deserialize, JsonSchema)]
pub struct SearchInput {
    /// 邮箱的 account_id 或完整邮箱地址。留空表示全部已授权邮箱。
    #[serde(default)]
    pub account: Option<String>,
    /// 文件夹 path，留空为收件箱 INBOX。
    #[serde(default)]
    pub folder: Option<String>,
    /// 关键词，匹配主题或发件人。
    #[serde(default)]
    pub keyword: Option<String>,
    /// 发件人的名称或地址。
    #[serde(default)]
    pub from: Option<String>,
    /// 正文包含的文字。部分服务器搜索正文较慢。
    #[serde(default)]
    pub body: Option<String>,
    /// 起始日期，格式 YYYY-MM-DD，包含当天。
    #[serde(default)]
    pub since: Option<String>,
    /// 截止日期，格式 YYYY-MM-DD，不包含当天。
    #[serde(default)]
    pub before: Option<String>,
    /// 只返回未读邮件。
    #[serde(default)]
    pub unread_only: bool,
    /// 每个邮箱最多返回多少封，1 到 50，默认 20。
    #[serde(default)]
    pub limit: Option<u32>,
    /// 每个邮箱跳过多少封较新的结果，用于翻页，默认 0。
    #[serde(default)]
    pub offset: u32,
}

#[derive(Default, Deserialize, JsonSchema)]
pub struct UnreadInput {
    /// 邮箱的 account_id 或完整邮箱地址。留空表示全部已授权邮箱。
    #[serde(default)]
    pub account: Option<String>,
    /// 文件夹 path，留空为收件箱 INBOX。
    #[serde(default)]
    pub folder: Option<String>,
    /// 每个邮箱最多返回多少封，1 到 50，默认 20。
    #[serde(default)]
    pub limit: Option<u32>,
}

#[derive(Deserialize, JsonSchema)]
pub struct ReadInput {
    /// 邮件所在邮箱的 account_id。
    pub account_id: String,
    /// 邮件所在文件夹的 path。
    pub folder: String,
    /// 搜索结果中的 uid_validity。
    pub uid_validity: u32,
    /// 搜索结果中的 uid。
    pub uid: u32,
}

/// 每条跨邮箱结果都带上来源。
#[derive(Clone, Serialize, JsonSchema)]
pub struct AccountInfo {
    pub account_id: String,
    /// 邮箱地址。
    pub account_email: String,
}

#[derive(Serialize, JsonSchema)]
pub struct AccountList {
    pub accounts: Vec<AccountInfo>,
}

#[derive(Serialize, JsonSchema)]
pub struct FolderInfo {
    /// 传给其他工具的原始路径。
    pub path: String,
    pub name: String,
    /// inbox、sent、drafts、archive、trash、junk、all、flagged 或 custom。
    pub kind: String,
    pub unread: u32,
}

#[derive(Serialize, JsonSchema)]
pub struct AccountFolders {
    #[serde(flatten)]
    pub account: AccountInfo,
    pub folders: Vec<FolderInfo>,
    /// 这个邮箱读取失败的原因。
    pub error: Option<String>,
}

#[derive(Serialize, JsonSchema)]
pub struct FolderList {
    pub accounts: Vec<AccountFolders>,
}

#[derive(Serialize, JsonSchema)]
pub struct MailItem {
    #[serde(flatten)]
    pub account: AccountInfo,
    pub folder: String,
    pub uid_validity: u32,
    pub uid: u32,
    pub from_name: String,
    pub from_address: String,
    pub subject: String,
    /// RFC 3339 时间（UTC）。邮件没有有效日期时为空。
    pub date: Option<String>,
    pub read: bool,
    pub starred: bool,
}

#[derive(Serialize, JsonSchema)]
pub struct AccountStatus {
    #[serde(flatten)]
    pub account: AccountInfo,
    /// 符合条件的邮件总数，可能多于本次返回的数量。
    pub total: usize,
    pub returned: usize,
    /// 这个邮箱读取失败的原因。
    pub error: Option<String>,
}

#[derive(Serialize, JsonSchema)]
pub struct MailList {
    /// 每个邮箱的查询情况。
    pub accounts: Vec<AccountStatus>,
    pub mails: Vec<MailItem>,
}

#[derive(Serialize, JsonSchema)]
pub struct MailContent {
    #[serde(flatten)]
    pub mail: MailItem,
    /// 以逗号分隔的收件地址。
    pub to: String,
    pub cc: String,
    pub reply_to: String,
    /// 纯文本正文。只有 HTML 的邮件会转换成文本。
    pub body: String,
    /// 正文过长时只返回开头部分。
    pub body_truncated: bool,
    pub attachments: Vec<String>,
}
