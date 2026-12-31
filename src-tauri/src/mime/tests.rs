//! 只使用测试邮件和临时文件，不连接邮箱，不弹出原生保存窗口。
use super::*;
use base64::{Engine, engine::general_purpose::STANDARD};

const PNG: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
const GIF: &str = "R0lGODlhAQABAIAAAAAAAP///ywAAAAAAQABAAACAUwAOw==";
const WEBP: &str = "UklGRhoAAABXRUJQVlA4TA0AAAAvAAAAEAcQERGIiP4HAA==";

fn raw(bytes: Vec<u8>) -> RawMail {
    RawMail {
        uid: 88,
        read: false,
        starred: true,
        bytes,
    }
}

/// 第二个附件用非 UTF-8 文本，验证下载时不会把字符集转换后的正文当作文件。
fn mixed(mime: &str, data: &str) -> Vec<u8> {
    format!(
        "From: me@example.org\r\n\
        MIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=part\r\n\r\n\
        --part\r\nContent-Type: text/plain\r\n\r\nHello\r\n\
        --part\r\nContent-Type: {mime}\r\n\
        Content-Disposition: attachment; filename=\"../pic.png\"\r\n\
        Content-Transfer-Encoding: base64\r\n\r\n{data}\r\n\
        --part\r\nContent-Type: text/plain; charset=iso-8859-1\r\n\
        Content-Disposition: attachment; filename=\"note.txt\"\r\n\
        Content-Transfer-Encoding: quoted-printable\r\n\r\ncaf=E9\r\n\
        --part--\r\n"
    )
    .into_bytes()
}

#[test]
fn summary_and_reply_use_decoded_headers_and_epoch_millis() {
    let raw = raw(b"From: =?utf-8?B?5bCP6ams?= <sender@example.org>\r\n\
        Subject: =?utf-8?B?5L2g5aW9?=\r\n\
        Date: Thu, 1 Jan 1970 08:00:02 +0800\r\n\
        Message-ID: <id@example.org>\r\n\
        Reply-To: Service <reply@example.org>\r\n\
        To: Team: a@example.org, b@example.org;\r\n\
        Cc: c@example.org\r\nBcc: d@example.org\r\n\r\n\
        A  B\r\n C"
        .to_vec());
    let item = summary(&raw, "test", "INBOX").unwrap();
    assert_eq!(item.id, 0);
    assert_eq!(item.account_id, "test");
    assert_eq!(item.folder, "INBOX");
    assert_eq!(item.date, 2000);
    assert_eq!(item.subject, "你好");
    assert_eq!(item.sender, "小马");
    assert_eq!(item.address, "sender@example.org");
    assert_eq!(item.preview, "A B C");
    assert!(!item.read && item.starred);
    let body = detail(&raw.bytes).unwrap();
    assert_eq!(body.message_id.as_deref(), Some("id@example.org"));
    assert_eq!(body.reply_to, "reply@example.org");
    assert_eq!(body.to, "a@example.org, b@example.org");
    assert_eq!(body.cc, "c@example.org");
    assert_eq!(body.bcc, "d@example.org");
    assert!(body.html.is_empty());
}

#[test]
fn html_only_has_readable_unicode_preview() {
    let text = "邮件".repeat(80);
    let raw =
        raw(format!("Content-Type: text/html; charset=utf-8\r\n\r\n<p>{text}</p>").into_bytes());
    let item = summary(&raw, "a", "b").unwrap();
    assert_eq!(item.preview, "邮件".repeat(60));
    assert_eq!(item.date, 0);
    let body = detail(&raw.bytes).unwrap();
    assert_eq!(body.text.trim(), text);
    assert!(body.html.starts_with("<p>"));
}

#[test]
fn multipart_alternative_keeps_both_versions() {
    let bytes = b"Content-Type: multipart/alternative; boundary=x\r\n\r\n\
        --x\r\nContent-Type: text/plain\r\n\r\nplain\r\n\
        --x\r\nContent-Type: text/html\r\n\r\n<b>rich</b>\r\n--x--\r\n";
    let body = detail(bytes).unwrap();
    assert_eq!(body.text, "plain");
    assert_eq!(body.html, "<b>rich</b>");
    assert!(body.files.is_empty());
}

#[test]
fn shared_attachment_order_and_checked_indices() {
    let raw = raw(mixed("image/png", PNG));
    let item = summary(&raw, "a", "b").unwrap();
    assert_eq!(item.attachments, 2);
    let body = detail(&raw.bytes).unwrap();
    assert_eq!(body.files, ["pic.png", "note.txt"]);
    assert_eq!(body.reply_to, "me@example.org");
    assert_eq!(item.preview, "Hello");
    assert!(attachment(&raw.bytes, 1, true).is_err());
    assert!(attachment(&raw.bytes, 2, true).is_err());
    assert!(attachment(&raw.bytes, usize::MAX, true).is_err());
    assert!(detail(&[]).is_err());
}

#[test]
fn image_urls_use_only_verified_types() {
    for (mime, data) in [("image/png", PNG), ("image/gif", GIF), ("image/webp", WEBP)] {
        assert_eq!(
            attachment(&mixed(mime, data), 0, true).unwrap(),
            format!("data:{mime};base64,{data}")
        );
    }
}

#[test]
fn jpeg_needs_a_frame_and_scan_data() {
    // 单像素灰度 JPEG。量化表与两个最小哈夫曼表用来验证可变长段的跳转。
    let mut bytes = b"\xff\xd8\xff\xdb\0\x43\0".to_vec();
    bytes.extend([1; 64]);
    bytes.extend(b"\xff\xc0\0\x0b\x08\0\x01\0\x01\x01\x01\x11\0");
    let truncated = STANDARD.encode([bytes.as_slice(), b"\xff\xd9"].concat());
    assert!(attachment(&mixed("image/jpeg", &truncated), 0, true).is_err());
    bytes.extend(b"\xff\xc4\0\x26");
    for id in [0, 0x10] {
        bytes.extend([id, 1]);
        bytes.extend([0; 16]);
    }
    bytes.extend(b"\xff\xda\0\x08\x01\x01\0\0\x3f\0\x3f\xff\xd9");
    let jpeg = STANDARD.encode(bytes);
    assert_eq!(
        attachment(&mixed("image/jpg", &jpeg), 0, true).unwrap(),
        format!("data:image/jpeg;base64,{jpeg}")
    );
}

#[test]
fn spoofed_and_oversized_images_never_become_urls() {
    let svg = STANDARD.encode(b"<svg></svg>");
    for mime in [
        "image/png",
        "image/svg+xml",
        "text/html",
        "application/octet-stream",
    ] {
        assert!(attachment(&mixed(mime, &svg), 0, true).is_err());
    }
    assert!(attachment(&mixed("image/gif", PNG), 0, true).is_err());
    let mut giant = STANDARD.decode(PNG).unwrap();
    giant[16..24].fill(255);
    assert!(attachment(&mixed("image/png", &STANDARD.encode(giant)), 0, true).is_err());
}

#[test]
fn default_names_never_supply_a_path_or_executable_suffix() {
    assert_eq!(files::name(None, 0), "附件-1.bin");
    assert_eq!(files::name(Some(".."), 1), "附件-2.bin");
    assert_eq!(files::name(Some(r"..\..\CON.txt"), 0), "_CON.txt");
    let name = files::name(Some("/tmp/.账单\u{202e}.pdf.exe \r"), 0);
    assert_eq!(files::suggestion(&name), "账单.pdf.exe.bin");
    let long = files::name(Some(&format!("{}.png", "测".repeat(120))), 0);
    assert!(long.ends_with(".png") && long.len() < 200);
}

#[test]
fn save_preserves_original_octets_and_never_overwrites() {
    let bytes = mixed("image/png", PNG);
    let mail = parse(&bytes).unwrap();
    let part = mail.attachment(1).unwrap();
    assert_eq!(files::save(None, &bytes, part).unwrap(), "");
    let path = std::env::temp_dir().join(format!(
        "ponymail-mime-{}-{}.txt",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    let status = files::save(Some(path.clone()), &bytes, part).unwrap();
    let again = files::save(Some(path.clone()), &bytes, mail.attachment(0).unwrap());
    let content = std::fs::read(&path);
    std::fs::remove_file(&path).unwrap();
    assert!(status.contains("已保存"));
    assert!(again.is_err());
    assert_eq!(content.unwrap(), b"caf\xe9");
}

#[test]
fn inline_images_are_keyed_by_content_id_and_checked() {
    let mail = format!(
        "From: me@example.org\r\nMIME-Version: 1.0\r\n\
        Content-Type: multipart/related; boundary=part\r\n\r\n\
        --part\r\nContent-Type: text/html\r\n\r\n<img src=\"cid:logo@x\">\r\n\
        --part\r\nContent-Type: image/png\r\nContent-ID: <logo@x>\r\n\
        Content-Disposition: inline\r\nContent-Transfer-Encoding: base64\r\n\r\n{PNG}\r\n\
        --part\r\nContent-Type: image/png\r\nContent-ID: <fake@x>\r\n\
        Content-Transfer-Encoding: base64\r\n\r\n{GIF}\r\n\
        --part\r\nContent-Type: image/svg+xml\r\nContent-ID: <vector@x>\r\n\r\n<svg/>\r\n\
        --part--\r\n"
    );
    let found = images(mail.as_bytes()).unwrap();
    assert_eq!(found.len(), 1);
    assert_eq!(found["logo@x"], format!("data:image/png;base64,{PNG}"));
    assert!(images(&mixed("image/png", PNG)).unwrap().is_empty());
}
