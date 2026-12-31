//! 将预置的服务端响应交给真实 imap 客户端解析，同时记录实际写出的命令。
//! 无套接字、无外部账户、无等待，不依赖 imap 的可选测试特性。
use super::*;
use crate::imap_client::{READ_TIMEOUT, timed_client};
use imap::{Client, Connection, extensions::idle::SetReadTimeout};
use std::{
    io::{self, Cursor, Read, Write},
    sync::{Arc, Mutex},
    time::Duration,
};

#[derive(Default)]
pub(in crate::imap_client) struct Trace {
    pub commands: Vec<u8>,
    timeout: Option<Duration>,
    end_error: Option<io::ErrorKind>,
}

struct Stream {
    replies: Cursor<Vec<u8>>,
    trace: Arc<Mutex<Trace>>,
}

impl Read for Stream {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = self.replies.read(buf)?;
        if n == 0
            && let Some(kind) = self.trace.lock().unwrap().end_error
        {
            return Err(kind.into());
        }
        Ok(n)
    }
}

impl Write for Stream {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        self.trace.lock().unwrap().commands.extend_from_slice(buf);
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl SetReadTimeout for Stream {
    fn set_read_timeout(&mut self, timeout: Option<Duration>) -> imap::Result<()> {
        self.trace.lock().unwrap().timeout = timeout;
        Ok(())
    }
}

/// 模拟构建器已读完问候，之后的登录、EXAMINE、SEARCH、FETCH 都走真实协议。
pub(in crate::imap_client) fn session(
    exists: u32,
    replies: &str,
) -> (MailSession, Arc<Mutex<Trace>>) {
    login(&format!(
        "a1 OK logged in\r\n* {exists} EXISTS\r\n* OK [UIDVALIDITY 7] stable\r\n\
         a2 OK [READ-ONLY] selected\r\n{replies}"
    ))
}

pub(in crate::imap_client) fn login(script: &str) -> (MailSession, Arc<Mutex<Trace>>) {
    let trace = Arc::new(Mutex::new(Trace::default()));
    let stream: Connection = Box::new(Stream {
        replies: Cursor::new(script.as_bytes().to_vec()),
        trace: trace.clone(),
    });
    let mut client = Client::new(stream);
    client.greeting_read = true;
    let client = timed_client(client).unwrap();
    assert!(client.greeting_read);
    let session = client.login("local", "test").unwrap();
    (session, trace)
}

#[test]
fn warm_page_uses_one_flags_request_without_any_body() {
    let mut responses = String::from("* SEARCH");
    let cached: Vec<_> = (1..=50).map(|id| (7, id)).collect();
    for (_, uid) in &cached {
        responses.push_str(&format!(" {uid}"));
    }
    responses.push_str("\r\na3 OK search\r\n");
    for (_, uid) in &cached {
        responses.push_str(&format!("* {uid} FETCH (FLAGS (\\Seen) UID {uid})\r\n"));
    }
    responses.push_str("a4 OK fetched\r\n");
    let (mut client, trace) = session(50, &responses);
    let (validity, rows) = page(&mut client, "INBOX", "UNDELETED", 0, &cached).unwrap();
    assert_eq!(validity, 7);
    assert_eq!(rows.len(), 50);
    assert!(
        rows.iter()
            .all(|m| m.bytes.is_empty() && m.read && !m.starred)
    );
    assert_eq!((rows[0].uid, rows[49].uid), (50, 1));
    let trace = trace.lock().unwrap();
    assert_eq!(trace.timeout, Some(READ_TIMEOUT));
    let commands = std::str::from_utf8(&trace.commands).unwrap();
    assert_eq!(commands.matches("UID FETCH").count(), 1);
    assert!(commands.contains("(UID FLAGS)\r\n"));
    assert!(!commands.contains("BODY"));
}

#[test]
fn mixed_cache_refreshes_flags_and_never_reuses_another_generation() {
    let (mut client, trace) = session(
        3,
        "* SEARCH 2 6 8\r\na3 OK search\r\n\
         * 2 FETCH (UID 6 FLAGS (\\Flagged))\r\na4 OK flags\r\n\
         * 1 FETCH (UID 2 FLAGS () BODY[] {3}\r\nold)\r\n\
         * 3 FETCH (UID 8 FLAGS (\\Seen) BODY[] {3}\r\nnew)\r\n\
         * 3 FETCH (UID 8 FLAGS (\\Flagged))\r\na5 OK bodies\r\n",
    );
    let cached = [(7, 6), (7, 6), (6, 8), (7, 40)];
    let (_, rows) = page(&mut client, "INBOX", "UNDELETED", 0, &cached).unwrap();
    assert_eq!(rows.iter().map(|m| m.uid).collect::<Vec<_>>(), [8, 6, 2]);
    assert_eq!(rows[0].bytes, b"new");
    assert!(rows[0].starred && !rows[0].read);
    assert!(rows[1].bytes.is_empty() && rows[1].starred);
    assert_eq!(rows[2].bytes, b"old");
    let trace = trace.lock().unwrap();
    let commands = std::str::from_utf8(&trace.commands).unwrap();
    assert!(commands.contains("UID FETCH 6 (UID FLAGS)\r\n"));
    assert!(commands.contains("UID FETCH 8,2 (UID FLAGS BODY.PEEK[])\r\n"));
}

#[test]
fn missing_duplicate_or_unrelated_uids_cannot_complete_a_page() {
    let (mut client, _) = session(
        2,
        "* SEARCH 11 12\r\na3 OK search\r\n\
         * 1 FETCH (UID 11 FLAGS ())\r\n* 1 FETCH (UID 11 FLAGS (\\Seen))\r\n\
         * 2 FETCH (UID 99 FLAGS ())\r\na4 OK partial\r\n",
    );
    assert!(page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 11), (7, 12)]).is_err());
}

#[test]
fn miss_needs_nonempty_body_and_a_live_uid() {
    for fields in [
        "FLAGS ()",
        "FLAGS () BODY[] {0}\r\n",
        "FLAGS (\\Deleted) BODY[] {1}\r\nX",
    ] {
        let (mut client, _) = session(
            1,
            &format!(
                "* SEARCH 8\r\na3 OK search\r\n* 1 FETCH (UID 8 {fields})\r\na4 OK fetched\r\n"
            ),
        );
        assert!(page(&mut client, "INBOX", "UNDELETED", 0, &[]).is_err());
    }
}

#[test]
fn incomplete_search_fails_but_deleted_messages_explain_a_short_page() {
    let (mut client, _) = session(
        2,
        "* SEARCH 2\r\na3 OK search\r\n* SEARCH\r\na4 OK deleted\r\n",
    );
    assert!(page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 2)]).is_err());

    let (mut client, _) = session(
        2,
        "* SEARCH 2\r\na3 OK search\r\n* SEARCH 1\r\na4 OK deleted\r\n\
         * 2 FETCH (UID 2 FLAGS ())\r\na5 OK fetched\r\n",
    );
    let (_, rows) = page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 2)]).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].uid, 2);
}

#[test]
fn empty_mailbox_requires_explicit_empty_search() {
    let (mut client, _) = session(0, "a3 OK no data\r\n");
    assert!(page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 2)]).is_err());
    let (mut client, _) = session(0, "* SEARCH\r\na3 OK empty\r\n");
    let (_, rows) = page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 2)]).unwrap();
    assert!(rows.is_empty());
}

#[test]
fn filtered_page_is_not_compared_to_total_mailbox_size() {
    let (mut client, _) = session(
        100,
        "* SEARCH 5 9\r\na3 OK search\r\n* 1 FETCH (UID 5 FLAGS ())\r\na4 OK fetched\r\n",
    );
    let (_, rows) = page(
        &mut client,
        "INBOX",
        &protocol::search("alice").unwrap(),
        1,
        &[(7, 5)],
    )
    .unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].uid, 5);
}

#[test]
fn stop_before_downloading_if_flags_incomplete_or_expunge_received() {
    for updates in ["", "* 1 FETCH (UID 5 FLAGS ())\r\n* 2 EXPUNGE\r\n"] {
        let (mut client, trace) = session(
            2,
            &format!("* SEARCH 5 9\r\na3 OK search\r\n{updates}a4 OK flags\r\n"),
        );
        let error = page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 5)]).err();
        assert_eq!(error.as_deref(), Some(INCOMPLETE));
        let trace = trace.lock().unwrap();
        assert!(
            !std::str::from_utf8(&trace.commands)
                .unwrap()
                .contains("BODY")
        );
    }
}

#[test]
fn incomplete_literal_and_read_timeouts_never_return_partial_rows() {
    for error in [
        None,
        Some(io::ErrorKind::TimedOut),
        Some(io::ErrorKind::WouldBlock),
    ] {
        let (mut client, trace) = session(
            2,
            "* SEARCH 5 9\r\na3 OK search\r\n* 1 FETCH (UID 5 FLAGS ())\r\na4 OK flags\r\n\
             * 2 FETCH (UID 9 FLAGS () BODY[] {500}\r\ntruncated",
        );
        trace.lock().unwrap().end_error = error;
        let result = page(&mut client, "INBOX", "UNDELETED", 0, &[(7, 5)]);
        let reason = result.err().expect("不能返回只有缓存命中项的半页");
        assert_eq!(reason.contains("超时"), error.is_some());
    }
}
