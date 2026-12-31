//! 把用户可编辑的邮件头与真正的投递信封分开构造，尤其不能把密送名单写进正文数据。

use std::collections::HashSet;

use lettre::{
    Address, Message,
    address::Envelope,
    message::{Mailbox, Mailboxes, MessageBuilder, header},
};

use crate::model::Draft;

/// 在 trim 或拆分之前检查原值，避免把换行伪装成普通空白。正文不受此限制。
pub(super) fn check_line(value: &str, field: &str) -> Result<(), String> {
    if value.contains(char::is_control) {
        return Err(format!("{field}不能包含换行或控制字符"));
    }
    Ok(())
}

/// 发件名与邮箱来自不同字段，分别传给 lettre，以便正确编码中文、引号和逗号。
pub(super) fn sender(email: &str, name: &str) -> Result<Mailbox, String> {
    check_line(email, "发件邮箱")?;
    check_line(name, "发件人名称")?;
    let email = email
        .trim()
        .parse::<Address>()
        .map_err(|_| "发件邮箱格式无效")?;
    let name = name.trim();
    Ok(Mailbox::new(
        (!name.is_empty()).then(|| name.to_owned()),
        email,
    ))
}

fn recipients(raw: &str, field: &str) -> Result<Vec<Mailbox>, String> {
    check_line(raw, field)?;
    // 引号中的逗号和分号属于显示名或邮箱本地部分；转义的引号不会结束引用。
    // 只在这里识别分隔符，单个地址是否合法交给 lettre 的完整邮箱解析器。
    let mut quoted = false;
    let mut escaped = false;
    let fields = raw.split(|c| {
        if escaped {
            escaped = false;
        } else if quoted && c == '\\' {
            escaped = true;
        } else if c == '"' {
            quoted = !quoted;
        } else if !quoted && matches!(c, ',' | ';' | '，' | '；') {
            return true;
        }
        false
    });
    fields
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .enumerate()
        .map(|(index, value)| {
            value
                .parse::<Mailbox>()
                .map_err(|_| format!("{field}第 {} 个地址格式无效", index + 1))
        })
        .collect()
}

/// 域名不区分大小写，但不能假定所有服务器都忽略邮箱本地部分的大小写。
fn address_key(mailbox: &Mailbox) -> (String, String) {
    (
        mailbox.email.user().to_owned(),
        mailbox.email.domain().to_lowercase(),
    )
}

pub(super) fn builder(sender: Mailbox, draft: &Draft) -> Result<MessageBuilder, String> {
    check_line(&draft.subject, "主题")?;
    let mut to = recipients(&draft.to, "收件人")?;
    let mut cc = recipients(&draft.cc, "抄送")?;
    let mut bcc = recipients(&draft.bcc, "密送")?;

    // 公开地址按“收件人优先”去重。若又指定为密送，无法同时满足公开和保密，
    // 明确报错让用户选择，不能默认将该地址展示给其他人。
    let mut seen = HashSet::new();
    to.retain(|m| seen.insert(address_key(m)));
    cc.retain(|m| seen.insert(address_key(m)));
    if bcc.iter().any(|m| seen.contains(&address_key(m))) {
        return Err("密送地址不能同时出现在收件人或抄送中".into());
    }
    bcc.retain(|m| seen.insert(address_key(m)));

    // RCPT TO 包含三类地址，即使只有密送也能投递。邮件头只写入公开的两类，
    // 不依赖客户端隐藏 Bcc，也不把密送名单转成可见的占位收件人。
    let targets = to
        .iter()
        .chain(&cc)
        .chain(&bcc)
        .map(|m| m.email.clone())
        .collect();
    let envelope = Envelope::new(Some(sender.email.clone()), targets)
        .map_err(|_| "请至少填写一个收件人、抄送或密送地址")?;
    let mut message = Message::builder()
        .envelope(envelope)
        .from(sender)
        .subject(&draft.subject)
        .message_id(None);
    if !to.is_empty() {
        message = message.header(header::To::from(Mailboxes::from(to)));
    }
    if !cc.is_empty() {
        message = message.header(header::Cc::from(Mailboxes::from(cc)));
    }
    if let Some(id) = &draft.reply_id {
        // 前端只提供直接父邮件的裸 ID，不能虚构更早的会话链，也不能复用父邮件的 ID。
        // 不少系统会生成不合规范的 ID。用户无法修改它，因此只放弃会话关联，不能阻止回信。
        if let Some(parent) = parent_id(id) {
            message = message.in_reply_to(parent.clone()).references(parent);
        }
    }
    Ok(message)
}

/// Message-ID 不是邮箱：左侧可能远超过邮箱用户名长度，右侧也允许方括号字面量。
/// 限定为一个不带尖括号的标识符，防止夹带其他引用或注入新头部。
fn parent_id(id: &str) -> Option<String> {
    let (left, right) = id.split_once('@')?;
    let literal = right.strip_prefix('[').and_then(|s| s.strip_suffix(']'));
    let valid_literal = literal.is_some_and(|s| {
        !s.is_empty()
            && s.bytes()
                .all(|b| b.is_ascii_graphic() && !b"[]\\<>@".contains(&b))
    });
    if id.len() + "In-Reply-To: <>".len() > 998
        || !dot_atom(left)
        || !(dot_atom(right) || valid_literal)
    {
        return None;
    }
    Some(format!("<{id}>"))
}

fn dot_atom(value: &str) -> bool {
    value.split('.').all(|part| {
        !part.is_empty()
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"!#$%&'*+-/=?^_\x60{|}~".contains(&b))
    })
}
