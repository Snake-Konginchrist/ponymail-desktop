//! 解析缓存里的原始邮件。这里不访问邮箱、远程图片或本地外部资源。
//! 邮件 HTML 是不可信数据，展示层必须净化后在隔离环境渲染，不能直接插入主页面。

mod files;
mod image;
#[cfg(test)]
mod tests;

use crate::model::{Detail, RawMail, Summary};
use mail_parser::{Address, Message, MessageParser, MimeHeaders};
use std::{borrow::Cow, collections::HashMap};

/// 三个入口使用同一个解析器和相同的附件顺序，保证详情中的下标始终指向同一项。
fn parse(bytes: &[u8]) -> Result<Message<'_>, String> {
    // mail-parser 的原文偏移量是 u32，过长的输入不能安全地回切附件。
    if bytes.is_empty() || bytes.len() > u32::MAX as usize {
        return Err("邮件原文为空或过大".into());
    }
    MessageParser::default()
        .parse(bytes)
        .filter(|mail| !mail.parts.is_empty())
        .ok_or_else(|| "无法解析邮件原文".into())
}

/// 保留发件人的显示名和实际地址，不能用显示名构造回复收件人。
pub fn summary(raw: &RawMail, account_id: &str, folder: &str) -> Result<Summary, String> {
    let mail = parse(&raw.bytes)?;
    let from = mail
        .from()
        .and_then(Address::first)
        .or_else(|| mail.sender().and_then(Address::first));
    let address = from
        .and_then(|addr| addr.address())
        .unwrap_or_default()
        .trim();
    let sender = from
        .and_then(|addr| addr.name())
        .map(str::trim)
        .filter(|name| !name.is_empty())
        .unwrap_or(if address.is_empty() {
            "未知发件人"
        } else {
            address
        });
    // 优先使用发件日期，其次是首个有效接收时间。缺失时保留稳定的 0，
    // 避免每次同步都把无日期的旧邮件排到列表顶部。
    let date = mail
        .date()
        .copied()
        .filter(|d| d.is_valid())
        .or_else(|| {
            mail.received_all()
                .filter_map(|r| r.date())
                .find(|d| d.is_valid())
        })
        .map_or(0, |date| date.to_timestamp() * 1000);

    Ok(Summary {
        id: 0,
        account_id: account_id.into(),
        folder: folder.into(),
        sender: sender.into(),
        address: address.into(),
        subject: mail
            .subject()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .unwrap_or("(无主题)")
            .into(),
        preview: preview(&plain(&mail)),
        date,
        read: raw.read,
        starred: raw.starred,
        attachments: mail.attachment_count(),
    })
}

/// 纯 HTML 邮件由解析器提取可读文本。部分发件端还会附带空的纯文本替代项，
/// 此时也要回退到 HTML 正文；不能误把附件里的文本当作正文。
fn plain<'a>(mail: &'a Message<'_>) -> Cow<'a, str> {
    (0..mail.text_body_count())
        .filter_map(|pos| mail.body_text(pos))
        .find(|s| !s.trim().is_empty())
        .or_else(|| html(mail).map(|s| mail_parser::decoders::html::html_to_text(s).into()))
        .unwrap_or_default()
}

fn html<'a>(mail: &'a Message<'_>) -> Option<&'a str> {
    mail.html_bodies()
        .filter(|part| part.is_text_html())
        .filter_map(|part| part.text_contents())
        .find(|s| !s.trim().is_empty())
}

/// 与移动端的单行摘要长度一致。逐字符截取，避免切断中文或复制整封长邮件。
fn preview(text: &str) -> String {
    text.split_whitespace()
        .flat_map(|word| word.chars().chain(std::iter::once(' ')))
        .take(120)
        .collect::<String>()
        .trim_end()
        .into()
}

/// 回复和转发时复用实际邮箱地址，展开地址组；显示名中的逗号不能产生额外收件人。
fn addresses(value: Option<&Address<'_>>) -> String {
    value
        .into_iter()
        .flat_map(Address::iter)
        .filter_map(|addr| addr.address())
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.contains(char::is_control))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn detail(bytes: &[u8]) -> Result<Detail, String> {
    let mail = parse(bytes)?;
    let mut reply_to = addresses(mail.reply_to());
    if reply_to.is_empty() {
        reply_to = addresses(mail.from().or_else(|| mail.sender()));
    }
    Ok(Detail {
        // 解析器返回裸 ID，发信模块会在构建 In-Reply-To 时自行添加尖括号。
        message_id: mail.message_id().map(str::to_owned),
        reply_to,
        to: addresses(mail.to()),
        cc: addresses(mail.cc()),
        bcc: addresses(mail.bcc()),
        text: plain(&mail).into_owned(),
        html: html(&mail).unwrap_or_default().into(),
        files: mail
            .attachments()
            .enumerate()
            .map(|(index, part)| files::name(part.attachment_name(), index))
            .collect(),
    })
}

/// 正文用 cid 引用的内嵌图片，仅在用户选择显示时解码。类型和尺寸限制与附件预览
/// 相同，不合格的图片直接略过，由页面显示替代文字。
pub fn images(bytes: &[u8]) -> Result<HashMap<String, String>, String> {
    // 单张图片另有上限，总量也要限制，避免大量图片占满页面内存。
    const LIMIT: usize = 40 * 1024 * 1024;
    let mail = parse(bytes)?;
    let mut size = 0;
    let mut found = HashMap::new();
    for part in &mail.parts {
        let Some(id) = part.content_id() else {
            continue;
        };
        let Ok(url) = image::data_url(part) else {
            continue;
        };
        size += url.len();
        if size > LIMIT {
            break;
        }
        found.entry(id.to_owned()).or_insert(url);
    }
    Ok(found)
}

/// 预览失败不会自动改为下载；只有明确的下载请求才允许显示保存对话框。
pub fn attachment(bytes: &[u8], index: usize, preview: bool) -> Result<String, String> {
    let mail = parse(bytes)?;
    let part = u32::try_from(index)
        .ok()
        .and_then(|id| mail.attachment(id))
        .ok_or("附件不存在，请刷新邮件后重试")?;
    if part.is_encoding_problem {
        return Err("附件编码损坏，无法安全解码".into());
    }
    if preview {
        return image::data_url(part);
    }
    let name = files::name(part.attachment_name(), index);
    let path = rfd::FileDialog::new()
        .set_title("保存邮件附件")
        .set_file_name(files::suggestion(&name))
        .save_file();
    files::save(path, bytes, part)
}
