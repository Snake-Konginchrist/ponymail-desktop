//! 命令行读信。直接调用只读入口，不依赖 MCP 和后台服务，便于判断问题出在哪一层。

use super::{check, text::*};
use crate::readonly::*;
use clap::{Args, Subcommand};
use serde::Serialize;

#[derive(Subcommand)]
pub enum Mail {
    /// 列出已授权的邮箱
    Accounts(Format),
    /// 列出文件夹和未读数
    Folders {
        /// 邮箱标识或完整地址，省略时为全部已授权邮箱
        #[arg(long)]
        account: Option<String>,
        #[command(flatten)]
        format: Format,
    },
    /// 搜索邮件，可组合多个条件
    Search {
        #[command(flatten)]
        scope: Scope,
        /// 主题或发件人中的关键词
        #[arg(long)]
        keyword: Option<String>,
        /// 发件人
        #[arg(long)]
        from: Option<String>,
        /// 正文中的文字
        #[arg(long)]
        body: Option<String>,
        /// 起始日期 YYYY-MM-DD，包含当天
        #[arg(long)]
        since: Option<String>,
        /// 截止日期 YYYY-MM-DD，不包含当天
        #[arg(long)]
        before: Option<String>,
        /// 每个邮箱跳过的封数，用于翻页
        #[arg(long, default_value_t = 0)]
        offset: u32,
        #[command(flatten)]
        format: Format,
    },
    /// 查看未读邮件
    Unread {
        #[command(flatten)]
        scope: Scope,
        #[command(flatten)]
        format: Format,
    },
    /// 读取一封邮件，不改变已读状态
    Read {
        /// 邮箱标识或完整地址
        #[arg(long)]
        account: String,
        #[arg(long, default_value = "INBOX")]
        folder: String,
        /// 搜索结果中的 uid_validity
        #[arg(long)]
        uid_validity: u32,
        /// 搜索结果中的 uid
        #[arg(long)]
        uid: u32,
        #[command(flatten)]
        format: Format,
    },
    /// 逐个邮箱实际读信，并确认已读状态没有改变
    Check {
        /// 邮箱标识或完整地址，省略时为全部已授权邮箱
        #[arg(long)]
        account: Option<String>,
    },
}

#[derive(Args)]
pub struct Scope {
    /// 邮箱标识或完整地址，省略时为全部已授权邮箱
    #[arg(long)]
    account: Option<String>,
    /// 文件夹路径，默认 INBOX
    #[arg(long)]
    folder: Option<String>,
    /// 每个邮箱最多返回的封数，1 到 50
    #[arg(long, default_value_t = 20)]
    limit: u32,
}

#[derive(Args)]
pub struct Format {
    /// 输出 JSON，字段与 MCP 工具一致
    #[arg(long)]
    json: bool,
}

pub fn run(command: Mail) -> Result<(), String> {
    let source = Source::local()?;
    match command {
        Mail::Accounts(format) => show(&source.accounts()?, &format, accounts),
        Mail::Folders { account, format } => {
            show(&source.folders(FolderInput { account })?, &format, folders)
        }
        Mail::Search {
            scope,
            keyword,
            from,
            body,
            since,
            before,
            offset,
            format,
        } => {
            let input = SearchInput {
                account: scope.account,
                folder: scope.folder,
                limit: Some(scope.limit),
                keyword,
                from,
                body,
                since,
                before,
                offset,
                unread_only: false,
            };
            show(&source.search(input)?, &format, mails)
        }
        Mail::Unread { scope, format } => {
            let input = UnreadInput {
                account: scope.account,
                folder: scope.folder,
                limit: Some(scope.limit),
            };
            show(&source.unread(input)?, &format, mails)
        }
        Mail::Read {
            account,
            folder,
            uid_validity,
            uid,
            format,
        } => {
            let input = ReadInput {
                account_id: account,
                folder,
                uid_validity,
                uid,
            };
            show(&source.read(input)?, &format, content)
        }
        Mail::Check { account } => check::run(&source, account),
    }
}

fn show<T: Serialize>(value: &T, format: &Format, text: fn(&T) -> String) -> Result<(), String> {
    if format.json {
        let json = serde_json::to_string_pretty(value).map_err(|_| "无法生成 JSON")?;
        println!("{json}");
    } else {
        println!("{}", clean(text(value).trim_end()));
    }
    Ok(())
}
