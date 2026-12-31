//! 不经过本地缓存的只读查询：列表只取邮件头，读信只取指定的一封。
use super::{
    MailSession, RawMail, failure, protocol,
    reader::{Part, fetch_batch},
};
use std::collections::HashMap;

/// 一页搜索结果。total 是全部匹配数，不受本页数量限制。
pub struct Found {
    pub validity: u32,
    pub total: usize,
    pub rows: Vec<RawMail>,
}

pub(super) fn headers(
    session: &mut MailSession,
    path: &str,
    criteria: &str,
    offset: u32,
    limit: usize,
) -> Result<Found, String> {
    let mailbox = session
        .examine(path)
        .map_err(|e| failure(e, "无法只读打开 IMAP 文件夹"))?;
    let validity = protocol::validity(mailbox.uid_validity, None)?;
    let mut ids = Vec::new();
    if mailbox.exists > 0 {
        ids.extend(
            session
                .uid_search(criteria)
                .map_err(|e| failure(e, "IMAP 服务端搜索失败"))?,
        );
    }
    let total = ids.len();
    let mut ids = protocol::latest(ids, offset);
    ids.truncate(limit);
    let mut found = HashMap::with_capacity(ids.len());
    if !ids.is_empty() {
        fetch_batch(session, &ids, Part::Header, &mut found)?;
    }
    let rows = ids.iter().filter_map(|uid| found.remove(uid)).collect();
    Ok(Found {
        validity,
        total,
        rows,
    })
}

/// UID 只在同一次 UIDVALIDITY 内有效。文件夹重建后必须重新搜索，不能误读另一封邮件。
pub(super) fn one(
    session: &mut MailSession,
    path: &str,
    validity: u32,
    uid: u32,
) -> Result<RawMail, String> {
    let mailbox = session
        .examine(path)
        .map_err(|e| failure(e, "无法只读打开 IMAP 文件夹"))?;
    protocol::validity(mailbox.uid_validity, Some(validity))?;
    let mut found = HashMap::new();
    fetch_batch(session, &[uid], Part::Full, &mut found)?;
    found
        .remove(&uid)
        .ok_or_else(|| "邮件已移动或删除，请重新搜索".into())
}

#[cfg(test)]
mod tests {
    use super::super::reader::tests::session;
    use super::*;

    #[test]
    fn listing_uses_examine_and_headers_only() {
        let (mut client, trace) = session(
            3,
            "* SEARCH 2 6 8\r\na3 OK search\r\n\
             * 3 FETCH (UID 8 FLAGS () BODY[HEADER] {14}\r\nSubject: B\r\n\r\n)\r\n\
             * 2 FETCH (UID 6 FLAGS (\\Seen) BODY[HEADER] {14}\r\nSubject: A\r\n\r\n)\r\n\
             a4 OK fetched\r\n",
        );
        let found = headers(&mut client, "INBOX", "UNDELETED UNSEEN", 0, 2).unwrap();
        assert_eq!((found.validity, found.total), (7, 3));
        assert_eq!(found.rows[0].uid, 8);
        assert!(!found.rows[0].read && found.rows[1].read);
        assert_eq!(found.rows[1].bytes, b"Subject: A\r\n\r\n");
        let commands = String::from_utf8(trace.lock().unwrap().commands.clone()).unwrap();
        assert!(commands.contains("UID SEARCH UNDELETED UNSEEN\r\n"));
        assert!(commands.contains("UID FETCH 8,6 (UID FLAGS BODY.PEEK[HEADER])\r\n"));
        readonly(&commands);
    }

    #[test]
    fn reading_peeks_one_message_in_the_same_generation() {
        let reply = "* 1 FETCH (UID 6 FLAGS () BODY[] {3}\r\nraw)\r\na3 OK fetched\r\n";
        let (mut client, trace) = session(1, reply);
        let mail = one(&mut client, "INBOX", 7, 6).unwrap();
        assert!(!mail.read);
        assert_eq!(mail.bytes, b"raw");
        let commands = String::from_utf8(trace.lock().unwrap().commands.clone()).unwrap();
        assert!(commands.contains("UID FETCH 6 (UID FLAGS BODY.PEEK[])\r\n"));
        readonly(&commands);

        let (mut client, _) = session(1, reply);
        assert!(one(&mut client, "INBOX", 8, 6).is_err());
        let (mut client, _) = session(1, "a3 OK nothing\r\n");
        assert!(one(&mut client, "INBOX", 7, 6).is_err());
    }

    fn readonly(commands: &str) {
        assert!(commands.contains("EXAMINE \"INBOX\"\r\n"));
        for word in ["SELECT", "STORE", "MOVE", "COPY", "EXPUNGE", "BODY["] {
            assert!(!commands.contains(word), "{word}");
        }
    }
}
