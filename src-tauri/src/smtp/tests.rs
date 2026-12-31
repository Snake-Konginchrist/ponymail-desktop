//! 离线测试只构造凭据、信封和 MIME 数据，不打开套接字，也不读取真实账户或附件。

use lettre::{Message, transport::smtp::authentication::Credentials};
use mail_parser::{MessageParser, MimeHeaders};

use super::{headers, identity, mime, prepare, smtp_host};
use crate::model::{Account, Draft, FileData};

const FROM: &str = "sender@example.org";

fn account() -> Account {
    Account {
        id: "local".into(),
        email: FROM.into(),
        login: "staff-42".into(),
        name: "小马".into(),
        imap_host: "imap.example.org".into(),
        imap_port: 993,
        imap_tls: true,
        smtp_host: "smtp.example.org".into(),
        smtp_port: 465,
        smtp_tls: true,
        signature: "不应自动追加".into(),
        color: String::new(),
        proxy: Default::default(),
    }
}

fn draft() -> Draft {
    Draft {
        account_id: "local".into(),
        to: "to@example.org".into(),
        cc: String::new(),
        bcc: String::new(),
        subject: "会议确认".into(),
        text: "已收到通知".into(),
        html: String::new(),
        files: Vec::new(),
        reply_id: None,
    }
}

fn compose(draft: &Draft) -> Result<Message, String> {
    mime::compose(headers::sender(FROM, "小马")?, draft)
}

fn file(name: &str, mime: &str, data: &str) -> FileData {
    FileData {
        name: name.into(),
        mime: mime.into(),
        data: data.into(),
    }
}

#[test]
fn login_is_not_the_sender() {
    let (sender, auth) = identity(&account(), " password ").unwrap();
    assert_eq!(
        auth,
        Credentials::new("staff-42".into(), " password ".into())
    );
    let message = mime::compose(sender, &draft()).unwrap();
    assert_eq!(message.envelope().from().unwrap().to_string(), FROM);
    let raw = message.formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    let from = parsed.from().unwrap().first().unwrap();
    assert_eq!(from.address(), Some(FROM));
    assert_eq!(from.name(), Some("小马"));
    assert_eq!(parsed.body_text(0).unwrap().trim_end(), "已收到通知");
    assert!(!String::from_utf8_lossy(&raw).contains("staff-42"));
}

#[test]
fn rejects_invalid_settings_before_connecting() {
    for host in [
        "",
        "smtp://example.org",
        "user@example.org",
        "mail:25",
        "a..b",
        "a\r\n",
    ] {
        assert!(smtp_host(host).is_err());
    }
    assert_eq!(smtp_host(" smtp.example.org ").unwrap(), "smtp.example.org");
    assert_eq!(smtp_host("::1").unwrap(), "::1");
    assert!(headers::sender("broken", "").is_err());
    assert!(headers::sender(FROM, "a\nBcc: x").is_err());
    let mut a = account();
    assert!(identity(&a, "").is_err());
    assert!(identity(&a, "pass\0word").is_err());
    a.smtp_port = 0;
    assert!(prepare(&a, "pass").is_err());
    a.login.clear();
    assert!(identity(&a, "pass").is_err());
}

#[test]
fn recipients_are_deduplicated_and_bcc_is_envelope_only() {
    let mut d = draft();
    d.to = r#""Last, First; Jr." <first@example.org>; second@example.org, "#.into();
    d.cc = "second@EXAMPLE.ORG；copy@example.org".into();
    d.bcc = "Private <hidden@example.org>,hidden@example.org".into();
    let mail = compose(&d).unwrap();
    let targets: Vec<_> = mail
        .envelope()
        .to()
        .iter()
        .map(ToString::to_string)
        .collect();
    assert_eq!(
        targets,
        [
            "first@example.org",
            "second@example.org",
            "copy@example.org",
            "hidden@example.org"
        ]
    );

    // 同时验证投递地址和最终 DATA 字节；只看 Bcc 头为空无法证明密送会被投递。
    let raw = mail.formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert!(parsed.to().unwrap().contains("first@example.org"));
    assert!(parsed.cc().unwrap().contains("copy@example.org"));
    assert!(parsed.bcc().is_none());
    let wire = String::from_utf8_lossy(&raw);
    assert!(!wire.contains("hidden@example.org"));
    assert!(!wire.contains("Private"));
}

#[test]
fn blind_only_is_private_and_conflicts_are_rejected() {
    let mut d = draft();
    d.to.clear();
    d.bcc = "hidden@example.org".into();
    let mail = compose(&d).unwrap();
    assert_eq!(mail.envelope().to()[0].to_string(), d.bcc);
    assert!(!String::from_utf8_lossy(&mail.formatted()).contains(&d.bcc));
    d.cc = d.bcc.clone();
    assert!(compose(&d).is_err());
}

#[test]
fn rejects_empty_invalid_and_injected_headers() {
    for to in [
        " , ; ",
        "one@example.org; invalid",
        "a@example.org\r\nBcc: b@example.org",
    ] {
        assert!(
            compose(&Draft {
                to: to.into(),
                ..draft()
            })
            .is_err()
        );
    }
    let mut d = draft();
    d.bcc = "private-invalid".into();
    assert!(!compose(&d).unwrap_err().contains(&d.bcc));
    d.bcc.clear();
    d.subject = "标题\nCc: leaked@example.org".into();
    assert!(compose(&d).is_err());
}

#[test]
fn replies_reference_the_parent_but_get_a_new_id() {
    let mut d = draft();
    d.reply_id = Some("parent.42+tag@example.org".into());
    let raw = compose(&d).unwrap().formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert_eq!(parsed.in_reply_to().as_text(), d.reply_id.as_deref());
    assert_eq!(parsed.references().as_text(), d.reply_id.as_deref());
    assert!(parsed.message_id().is_some());
    assert_ne!(parsed.message_id(), d.reply_id.as_deref());
    for id in ["", "<x@y>", "a..b@c", "x@y z@t", "x@y\r\nBcc: z@t"] {
        // 不合规范的 ID 不写入邮件头，也不能借机注入其他头部，但回信仍可寄出。
        d.reply_id = Some(id.into());
        let raw = compose(&d).unwrap().formatted();
        let parsed = MessageParser::default().parse(&raw).unwrap();
        assert!(parsed.in_reply_to().as_text().is_none());
        assert!(parsed.references().as_text().is_none());
        assert!(!String::from_utf8_lossy(&raw).contains("Bcc"));
    }
}

#[test]
fn single_bodies_and_alternatives_have_distinct_mime_types() {
    let mut d = draft();
    let raw = compose(&d).unwrap().formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert!(parsed.is_content_type("text", "plain"));
    assert_eq!(parsed.subject(), Some("会议确认"));
    assert_eq!(parsed.body_text(0).unwrap().trim_end(), d.text);

    d.html = "<p>已收到通知</p>".into();
    let raw = compose(&d).unwrap().formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert!(parsed.is_content_type("multipart", "alternative"));
    assert_eq!(parsed.body_text(0).unwrap().trim_end(), d.text);
    assert_eq!(parsed.body_html(0).unwrap().trim_end(), d.html);

    d.text.clear();
    let raw = compose(&d).unwrap().formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert!(parsed.is_content_type("text", "html"));
    assert_eq!(parsed.body_html(0).unwrap().trim_end(), d.html);
}

#[test]
fn attachments_round_trip_without_changing_bytes() {
    let mut d = draft();
    d.html = "<p>已收到通知</p>".into();
    d.files = vec![
        file("资料.bin", "", "AP8K"),
        file("note.txt", "text/plain", "YQpi"),
    ];
    let raw = compose(&d).unwrap().formatted();
    let parsed = MessageParser::default().parse(&raw).unwrap();
    assert!(parsed.is_content_type("multipart", "mixed"));
    assert_eq!(parsed.body_text(0).unwrap().trim_end(), d.text);
    assert_eq!(parsed.body_html(0).unwrap().trim_end(), d.html);
    assert_eq!(parsed.attachment_count(), 2);
    let binary = parsed.attachment(0).unwrap();
    assert_eq!(binary.attachment_name(), Some("资料.bin"));
    assert!(binary.is_content_type("application", "octet-stream"));
    assert_eq!(binary.contents(), &[0, 255, 10]);
    assert_eq!(parsed.attachment(1).unwrap().contents(), b"a\nb");
}

#[test]
fn bad_attachments_abort_the_whole_message() {
    for invalid in [
        file("../file", "", ""),
        file("a\r\nX: b", "", ""),
        file("data", "invalid", ""),
        file("data", "text/plain\nX: b", ""),
        file("data", "", "not-base64!"),
    ] {
        let mut d = draft();
        d.files = vec![file("empty.bin", "", ""), invalid];
        assert!(compose(&d).unwrap_err().contains("附件 2"));
    }
}
