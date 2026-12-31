//! 只消费草稿里的正文和附件字节。文件名用于显示，不解析为本机路径，也不读取文件。

use base64::{Engine as _, engine::general_purpose::STANDARD};
use lettre::{
    Message,
    message::{
        Attachment, Body, Mailbox, MultiPart, SinglePart,
        header::{ContentTransferEncoding, ContentType},
    },
};

use super::headers;
use crate::model::{Draft, FileData};

/// 与 src/compose/files.ts 一致：限制的是所有 Base64 字符串的总字节数，包含补位。
const MAX_ENCODED_BYTES: usize = 15 * 1024 * 1024;

pub(super) fn compose(sender: Mailbox, draft: &Draft) -> Result<Message, String> {
    let builder = headers::builder(sender, draft)?;
    let files = &draft.files;
    let encoded_size: usize = files.iter().map(|file| file.data.len()).sum();
    if encoded_size > MAX_ENCODED_BYTES {
        return Err("附件编码后合计不能超过 15 MB".into());
    }
    if files.is_empty()
        && draft.subject.trim().is_empty()
        && draft.text.trim().is_empty()
        && draft.html.trim().is_empty()
    {
        return Err("请填写主题、正文或添加附件".into());
    }

    // 签名由前端按本次写信偏好合入两种正文，不再读取账户签名。
    // 传入 String 而不是字节数组，lettre 会声明 UTF-8 并处理行尾和传输编码。
    let invalid = |_| "无法构建邮件，请检查发件人和邮件头".to_owned();
    let mut mixed = if !draft.text.is_empty() && !draft.html.is_empty() {
        // 两个版本是同一份内容，放入 alternative，纯文本在前、富文本在后。
        let body = MultiPart::alternative_plain_html(draft.text.clone(), draft.html.clone());
        if files.is_empty() {
            return builder.multipart(body).map_err(invalid);
        }
        MultiPart::mixed().multipart(body)
    } else {
        // 单一正文不造空的替代版本。仅含附件的邮件也保留一个空的纯文本正文部分。
        let body = if draft.html.is_empty() {
            SinglePart::plain(draft.text.clone())
        } else {
            SinglePart::html(draft.html.clone())
        };
        if files.is_empty() {
            return builder.singlepart(body).map_err(invalid);
        }
        MultiPart::mixed().singlepart(body)
    };

    // 附件与正文是并列关系。逐个处理，避免同时保存整批附件的解码副本。
    for (index, file) in files.iter().enumerate() {
        let part = attachment(file).map_err(|reason| format!("附件 {}：{reason}", index + 1))?;
        mixed = mixed.singlepart(part);
    }
    builder.multipart(mixed).map_err(invalid)
}

fn attachment(file: &FileData) -> Result<SinglePart, String> {
    headers::check_line(&file.name, "文件名")?;
    if matches!(file.name.trim(), "" | "." | "..") || file.name.contains(['/', '\\']) {
        return Err("文件名不能为空或包含路径".into());
    }
    headers::check_line(&file.mime, "MIME 类型")?;
    let mime = match file.mime.trim() {
        "" => "application/octet-stream",
        value => value,
    };
    // 附件是单个文件；通配符和需要另行构造边界的 multipart 不是可用的文件类型。
    let media = mime.split(';').next().unwrap_or_default();
    if media.contains('*')
        || media
            .split('/')
            .next()
            .is_some_and(|s| s.eq_ignore_ascii_case("multipart"))
    {
        return Err("附件 MIME 类型无效".into());
    }
    let content_type = ContentType::parse(mime).map_err(|_| "附件 MIME 类型无效")?;

    // IPC 的 Base64 不等同于 MIME 的折行格式。先严格解码，再让 lettre 以二进制
    // 方式编码，避免把文本型附件的换行改为 CRLF，或把原始 Base64 当作文件内容。
    let bytes = STANDARD.decode(&file.data).map_err(|_| "Base64 数据无效")?;
    let body = Body::new_with_encoding(bytes, ContentTransferEncoding::Base64)
        .map_err(|_| "无法编码附件")?;
    Ok(Attachment::new(file.name.clone()).body(body, content_type))
}
