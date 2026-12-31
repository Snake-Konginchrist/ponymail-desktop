//! 只使用临时数据库和内存邮件，不读取本机账户、不访问系统凭据和网络。
use super::*;
use rusqlite::params;

fn account(id: &str) -> Account {
    Account {
        id: id.into(),
        email: format!("{id}@example.org"),
        login: format!("login-{id}"),
        name: String::new(),
        imap_host: format!("imap-{id}.example.org"),
        imap_port: 993,
        imap_tls: true,
        smtp_host: String::new(),
        smtp_port: 465,
        smtp_tls: true,
        signature: String::new(),
        color: String::new(),
        proxy: Default::default(),
    }
}

fn raw(uid: u32, day: u32, subject: &str) -> RawMail {
    let bytes = format!(
        "From: Sender <s@example.org>\r\nTo: a@example.org\r\n\
         Date: {day} Jan 2027 08:00:00 +0800\r\nSubject: {subject}\r\n\r\n"
    );
    RawMail {
        uid,
        read: false,
        starred: false,
        bytes: bytes.into_bytes(),
    }
}

#[test]
fn accounts_come_from_the_client_database_without_login_details() {
    let file = std::env::temp_dir().join(format!("ponymail-mcp-{}", uuid::Uuid::new_v4()));
    let source = Source::new(Store(file.clone()));
    assert!(source.accounts().unwrap().accounts.is_empty());
    assert!(!file.exists());

    source.store.init().unwrap();
    let db = source.store.open().unwrap();
    for id in ["a", "b"] {
        db.execute(
            "INSERT INTO accounts(id,email,profile) VALUES(?,?,?)",
            params![
                id,
                format!("{id}@example.org"),
                crate::db::encode(&account(id)).unwrap()
            ],
        )
        .unwrap();
    }
    use crate::readonly::permissions::set;
    assert!(source.accounts().unwrap().accounts.is_empty());
    assert!(source.pick(None).is_err());
    assert!(set(&db, "missing", true).is_err());
    set(&db, "a", true).unwrap();
    assert_eq!(source.pick(None).unwrap().len(), 1);
    assert!(source.pick(Some("b")).is_err());
    assert!(source.pick(Some("B@example.org")).is_err());
    set(&db, "b", true).unwrap();
    let json = serde_json::to_string(&source.accounts().unwrap()).unwrap();
    assert!(json.contains("a@example.org") && json.contains("b@example.org"));
    assert!(!json.contains("login-") && !json.contains("imap-"));
    assert_eq!(source.pick(None).unwrap().len(), 2);
    assert_eq!(source.pick(Some("B@example.org")).unwrap()[0].id, "b");
    assert_eq!(source.pick(Some("a")).unwrap().len(), 1);
    assert!(source.pick(Some("c")).is_err());
    set(&db, "b", false).unwrap();
    assert!(source.pick(Some("b")).is_err());
    assert!(source.pick(Some("B@example.org")).is_err());
    assert_eq!(source.accounts().unwrap().accounts.len(), 1);
    db.execute("DELETE FROM accounts WHERE id='a'", []).unwrap();
    let count: i64 = db
        .query_row("SELECT count(*) FROM readonly_grants", [], |r| r.get(0))
        .unwrap();
    assert_eq!(count, 0);
    drop(db);
    for suffix in ["", "-wal", "-shm"] {
        let mut path = file.clone().into_os_string();
        path.push(suffix);
        let _ = std::fs::remove_file(path);
    }
}

#[test]
fn results_are_merged_by_time_with_their_source_and_isolated_errors() {
    let accounts = [account("a"), account("b"), account("c")];
    let found = |rows: Vec<RawMail>| {
        Ok(Found {
            validity: 7,
            total: 9,
            rows,
        })
    };
    let list = merge(
        &accounts,
        INBOX,
        vec![
            found(vec![raw(3, 3, "new"), raw(1, 1, "old")]),
            Err("登录失败".into()),
            found(vec![raw(3, 2, "middle")]),
        ],
    );
    let order: Vec<_> = list
        .mails
        .iter()
        .map(|m| (m.subject.as_str(), m.account.account_email.as_str(), m.uid))
        .collect();
    assert_eq!(
        order,
        [
            ("new", "a@example.org", 3),
            ("middle", "c@example.org", 3),
            ("old", "a@example.org", 1)
        ]
    );
    assert_eq!(list.mails[0].date.as_deref(), Some("2027-01-03T00:00:00Z"));
    assert_eq!((list.accounts[0].total, list.accounts[0].returned), (9, 2));
    assert_eq!(list.accounts[1].error.as_deref(), Some("登录失败"));
}

#[test]
fn slow_or_failing_accounts_do_not_block_the_others() {
    let accounts = [account("a"), account("b")];
    let barrier = std::sync::Barrier::new(2);
    let results = each(&accounts, |a| {
        // 两个任务必须同时在运行才能越过这里。
        barrier.wait();
        if a.id == "a" {
            Err("失败".into())
        } else {
            Ok(a.id.clone())
        }
    });
    assert!(results[0].is_err());
    assert_eq!(results[1].as_deref(), Ok("b"));
}

#[test]
fn reading_returns_body_recipients_and_attachment_names() {
    let mail = RawMail {
        bytes: b"From: S <s@example.org>\r\nTo: a@example.org, b@example.org\r\n\
          Subject: Hi\r\nMIME-Version: 1.0\r\nContent-Type: multipart/mixed; boundary=p\r\n\r\n\
          --p\r\nContent-Type: text/html\r\n\r\n<p>Hello</p>\r\n\
          --p\r\nContent-Type: application/pdf\r\n\
          Content-Disposition: attachment; filename=\"a.pdf\"\r\n\r\nx\r\n--p--\r\n"
            .to_vec(),
        ..raw(5, 1, "")
    };
    let result = content(&account("a"), INBOX, 7, &mail).unwrap();
    assert_eq!(result.to, "a@example.org, b@example.org");
    assert_eq!(result.body.trim(), "Hello");
    assert_eq!(result.attachments, ["a.pdf"]);
    assert!(!result.body_truncated && !result.mail.read);
    assert!(result.mail.date.is_none());

    let long = RawMail {
        bytes: format!("Subject: long\r\n\r\n{}", "马".repeat(BODY_CHARS + 1)).into_bytes(),
        ..raw(5, 1, "")
    };
    let mut long = long;
    long.bytes
        .splice(0..0, *b"Content-Type: text/plain; charset=utf-8\r\n");
    let result = content(&account("a"), INBOX, 7, &long).unwrap();
    assert!(result.body_truncated);
    assert_eq!(result.body.chars().count(), BODY_CHARS);
}
