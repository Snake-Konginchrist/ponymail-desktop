//! 在本机回环地址上模拟代理，不访问外部网络。
use super::*;
use std::{net::TcpListener, thread::JoinHandle};

fn proxy(kind: ProxyKind, port: u16, user: &str) -> Proxy {
    Proxy {
        enabled: true,
        kind,
        host: "127.0.0.1".into(),
        port,
        user: user.into(),
        smtp: true,
    }
}

/// 依次读取指定长度并应答，返回收到的全部内容。
fn fake(steps: Vec<(usize, &'static [u8])>) -> (u16, JoinHandle<Vec<u8>>) {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let server = std::thread::spawn(move || {
        let (mut stream, _) = listener.accept().unwrap();
        let mut seen = Vec::new();
        for (length, reply) in steps {
            let mut bytes = vec![0; length];
            stream.read_exact(&mut bytes).unwrap();
            seen.extend(bytes);
            stream.write_all(reply).unwrap();
        }
        seen
    });
    (port, server)
}

#[test]
fn http_tunnel_keeps_the_first_bytes_of_the_mail_server() {
    let request = "CONNECT imap.example.org:993 HTTP/1.1\r\nHost: imap.example.org:993\r\n\
                   Proxy-Authorization: Basic dTpw\r\n\r\n";
    let (port, server) = fake(vec![(
        request.len(),
        b"HTTP/1.1 200 OK\r\nX: y\r\n\r\n* OK hi",
    )]);
    let mut stream = open(
        &proxy(ProxyKind::Http, port, "u"),
        "p",
        "imap.example.org",
        993,
    )
    .unwrap();
    assert_eq!(&receive::<7>(&mut stream).unwrap(), b"* OK hi");
    assert_eq!(server.join().unwrap(), request.as_bytes());
}

#[test]
fn socks_sends_the_name_and_password_only_when_asked() {
    let done: &[u8] = b"\x05\x00\x00\x03\x04abcd\x00\x01* OK hi";
    let connect = b"\x05\x01\x00\x03\x10imap.example.org\x03\xe1";
    let (port, server) = fake(vec![(3, b"\x05\x00"), (connect.len(), done)]);
    let mut stream = open(
        &proxy(ProxyKind::Socks5, port, ""),
        "",
        "imap.example.org",
        993,
    )
    .unwrap();
    assert_eq!(&receive::<7>(&mut stream).unwrap(), b"* OK hi");
    assert_eq!(
        server.join().unwrap(),
        [&b"\x05\x01\x00"[..], connect].concat()
    );

    let (port, server) = fake(vec![
        (4, b"\x05\x02"),
        (5, b"\x01\x00"),
        (connect.len(), done),
    ]);
    open(
        &proxy(ProxyKind::Socks5, port, "u"),
        "p",
        "imap.example.org",
        993,
    )
    .unwrap();
    let seen = server.join().unwrap();
    assert_eq!(&seen[4..9], b"\x01\x01u\x01p");
}

#[test]
fn failures_are_explained_without_secrets() {
    let length = "CONNECT a.b:1 HTTP/1.1\r\nHost: a.b:1\r\n\r\n".len();
    for (reply, expected) in [
        (&b"HTTP/1.1 407 Auth\r\n\r\n"[..], DENIED),
        (b"HTTP/1.1 502 Bad\r\n\r\n", UNREACHABLE),
        (b"SSH-2.0 x\r\n\r\n", BROKEN),
    ] {
        let (port, _server) = fake(vec![(length, reply)]);
        let error = open(&proxy(ProxyKind::Http, port, ""), "", "a.b", 1).unwrap_err();
        assert_eq!(error, expected);
    }
    let (port, _server) = fake(vec![(4, b"\x05\x02"), (10, b"\x01\x01")]);
    let error = open(&proxy(ProxyKind::Socks5, port, "user"), "word", "a.b", 1).unwrap_err();
    assert_eq!(error, DENIED);
}

#[test]
fn invalid_settings_never_reach_the_network() {
    for (host, port, user) in [
        ("", 1, ""),
        ("a b", 1, ""),
        ("http://a", 1, ""),
        ("a", 0, ""),
        ("a", 1, "x\r\ny"),
        ("a", 1, "x:y"),
    ] {
        let mut bad = proxy(ProxyKind::Http, port, user);
        bad.host = host.into();
        assert!(check(&bad).is_err());
    }
}

#[test]
fn relay_forwards_both_ways_and_closes_together() {
    let (port, server) = fake(vec![(5, b"hello")]);
    let tunnel = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut local = TcpStream::connect(("127.0.0.1", relay(tunnel).unwrap())).unwrap();
    local.set_read_timeout(Some(WAIT)).unwrap();
    local.write_all(b"EHLO.").unwrap();
    let mut reply = Vec::new();
    // 服务器断开后本机一侧也必须结束，不能一直等待。
    local.read_to_end(&mut reply).unwrap();
    assert_eq!(reply, b"hello");
    assert_eq!(server.join().unwrap(), b"EHLO.");
}
