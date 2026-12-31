//! 真实读信自检。只输出数量和状态，不显示主题、发件人和正文，结果可以放心转发。

use crate::readonly::*;

pub fn run(source: &Source, account: Option<String>) -> Result<(), String> {
    let folders = source.folders(FolderInput { account })?;
    let mut failed = 0;
    for entry in &folders.accounts {
        println!("{}", entry.account.account_email);
        let result = match &entry.error {
            Some(error) => Err(error.clone()),
            None => {
                println!("  文件夹：{} 个", entry.folders.len());
                read(source, &entry.account.account_id)
            }
        };
        match result {
            Ok(text) => println!("  通过：{text}"),
            Err(error) => {
                failed += 1;
                println!("  失败：{error}");
            }
        }
    }
    let total = folders.accounts.len();
    println!("\n{} 个邮箱通过，{failed} 个失败", total - failed);
    if failed > 0 {
        return Err("部分邮箱未通过读信检查".into());
    }
    Ok(())
}

/// 优先选未读邮件，因为只有它能证明读信没有设置已读标记。
/// 每一步都重新登录，读后的状态来自服务器，不是本次会话里的旧值。
fn read(source: &Source, account: &str) -> Result<String, String> {
    let find = |unread_only| {
        let mut list = source.search(SearchInput {
            account: Some(account.into()),
            limit: Some(1),
            unread_only,
            ..SearchInput::default()
        })?;
        match list.accounts.remove(0).error {
            Some(error) => Err(error),
            None => Ok(list.mails.pop()),
        }
    };
    let mail = match find(true)? {
        Some(mail) => mail,
        None => find(false)?.ok_or("收件箱里没有邮件，无法检查读信")?,
    };
    let input = || ReadInput {
        account_id: account.into(),
        folder: mail.folder.clone(),
        uid_validity: mail.uid_validity,
        uid: mail.uid,
    };
    let first = source.read(input())?;
    let after = source.read(input())?.mail.read;
    let name = |read| if read { "已读" } else { "未读" };
    if after != mail.read {
        return Err(format!(
            "读信后状态由{}变为{}，也可能是其他客户端同时操作",
            name(mail.read),
            name(after)
        ));
    }
    let mut text = format!(
        "已读取 uid {}，正文 {} 字，附件 {} 个，读前读后均为{}",
        mail.uid,
        first.body.chars().count(),
        first.attachments.len(),
        name(after)
    );
    if after {
        text += "（收件箱没有未读邮件，未能检查未读状态）";
    }
    Ok(text)
}
