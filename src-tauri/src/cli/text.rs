//! 把读取结果排成终端文字，不访问邮箱。

use crate::readonly::*;

/// 邮件内容不可信。去掉控制字符，避免借终端转义序列伪造输出或改写剪贴板。
pub fn clean(text: &str) -> String {
    text.chars()
        .filter(|c| matches!(c, '\n' | '\t') || !c.is_control())
        .collect()
}

pub fn accounts(list: &AccountList) -> String {
    if list.accounts.is_empty() {
        return "没有已授权的邮箱，请在桌面版设置中开启 MCP / CLI 只读权限".into();
    }
    list.accounts
        .iter()
        .map(|a| format!("{}  {}\n", a.account_email, a.account_id))
        .collect()
}

pub fn folders(list: &FolderList) -> String {
    let mut text = String::new();
    for entry in &list.accounts {
        text += &format!("{}\n", entry.account.account_email);
        if let Some(error) = &entry.error {
            text += &format!("  失败：{error}\n");
        }
        for folder in &entry.folders {
            text += &format!(
                "  {}  未读 {}  路径 {}\n",
                folder.name, folder.unread, folder.path
            );
        }
    }
    text
}

pub fn mails(list: &MailList) -> String {
    let mut text = String::new();
    for status in &list.accounts {
        let email = &status.account.account_email;
        text += &match &status.error {
            Some(error) => format!("{email}  失败：{error}\n"),
            None => format!(
                "{email}  共 {} 封，显示 {}\n",
                status.total, status.returned
            ),
        };
    }
    for mail in &list.mails {
        text += &format!(
            "\n{} {}\n  {} <{}>  {}\n  {}  {}  uid-validity {}  uid {}\n",
            if mail.read { "已读" } else { "未读" },
            mail.subject,
            mail.from_name,
            mail.from_address,
            mail.date.as_deref().unwrap_or("无日期"),
            mail.account.account_email,
            mail.folder,
            mail.uid_validity,
            mail.uid,
        );
    }
    text
}

pub fn content(value: &MailContent) -> String {
    let mail = &value.mail;
    let mut text = format!(
        "邮箱：{}\n主题：{}\n发件人：{} <{}>\n收件人：{}\n",
        mail.account.account_email, mail.subject, mail.from_name, mail.from_address, value.to
    );
    if !value.cc.is_empty() {
        text += &format!("抄送：{}\n", value.cc);
    }
    text += &format!(
        "日期：{}\n状态：{}\n",
        mail.date.as_deref().unwrap_or("无日期"),
        if mail.read { "已读" } else { "未读" }
    );
    if !value.attachments.is_empty() {
        text += &format!("附件：{}\n", value.attachments.join("、"));
    }
    text += &format!("\n{}", value.body);
    if value.body_truncated {
        text += "\n（正文过长，只显示开头）";
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mail_text_cannot_control_the_terminal() {
        assert_eq!(
            clean("a\u{1b}]52;c;x\u{7}\r\nb\tc\u{9b}31m"),
            "a]52;c;x\nb\tc31m"
        );
    }
}
