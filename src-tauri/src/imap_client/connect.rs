//! 建立已加密的 IMAP 连接。未启用代理时直接连接，启用后先经代理打通到服务器的通道，
//! 加密仍在本机与邮箱服务器之间完成，代理看不到登录密码和邮件内容。

use super::READ_TIMEOUT;
use crate::{model::Account, proxy, secret::Secret};
use imap::{
    Client, ClientBuilder, Connection, ConnectionMode, Error, extensions::idle::SetReadTimeout,
};
use native_tls::TlsConnector;
use std::{
    io::{Read, Write},
    net::TcpStream,
};

const NO_STARTTLS: &str = "服务器不支持 STARTTLS，已拒绝明文登录";

pub(super) fn open(a: &Account, secret: &Secret, host: &str) -> Result<Client<Connection>, String> {
    let client = if a.proxy.enabled {
        let stream = proxy::open(&a.proxy, &secret.proxy, host, a.imap_port)?;
        encrypt(stream, host, a.imap_tls).map_err(|err| match err {
            Error::StartTlsNotAvailable => NO_STARTTLS,
            _ => "已连上代理，但无法与邮箱服务器建立加密连接，请检查服务器、端口和证书",
        })?
    } else {
        direct(a, host)?
    };
    timed(client)
}

/// 禁止自动协商模式：即使端口不是 993，也严格遵循账户配置。
/// StartTls 会在服务端不支持升级时直接失败；两种模式都使用默认的证书及主机名校验。
fn direct(a: &Account, host: &str) -> Result<Client<Connection>, String> {
    let mode = if a.imap_tls {
        ConnectionMode::Tls
    } else {
        ConnectionMode::StartTls
    };
    ClientBuilder::new(host, a.imap_port)
        .mode(mode)
        .connect()
        .map_err(|err| match err {
            Error::StartTlsNotAvailable => NO_STARTTLS.into(),
            _ => "无法建立 IMAP 加密连接，请检查网络、服务器、端口和证书".into(),
        })
}

/// 构建器只能自己发起连接，不能使用已有的通道，因此这里按相同规则完成加密。
/// 域名和证书始终按邮箱服务器校验，与代理无关。
fn encrypt(mut stream: TcpStream, host: &str, implicit: bool) -> imap::Result<Client<Connection>> {
    if !implicit {
        let mut plain = Client::new(stream);
        plain.read_greeting()?;
        if !plain.capabilities()?.has_str("STARTTLS") {
            return Err(Error::StartTlsNotAvailable);
        }
        stream = plain.into_inner()?;
        upgrade(&mut stream)?;
    }
    let encrypted = TlsConnector::new()?.connect(host, stream)?;
    let mut client = Client::new(Box::new(encrypted) as Connection);
    if implicit {
        client.read_greeting()?;
    } else {
        client.greeting_read = true;
    }
    Ok(client)
}

/// 逐字节读取应答，恰好停在行尾。之后的内容全部交给加密层，
/// 混入的明文会让握手失败，不会被当作可信的应答。
fn upgrade(stream: &mut TcpStream) -> imap::Result<()> {
    stream.write_all(b"s1 STARTTLS\r\n")?;
    let mut line = Vec::new();
    while !line.ends_with(b"\r\n") && line.len() < 1024 {
        let mut byte = [0];
        stream.read_exact(&mut byte)?;
        line.push(byte[0]);
    }
    if line.to_ascii_uppercase().starts_with(b"S1 OK") {
        Ok(())
    } else {
        Err(Error::StartTlsNotAvailable)
    }
}

/// imap 3 的构建器不暴露套接字选项；连接后取回同一条已验证的加密流，
/// 在登录前设置每次阻塞读取的超时。问候已读取，不能再等第二次。
/// 此处不改变握手、证书校验或 STARTTLS 协商，也不是整个同步任务的总时限。
pub(super) fn timed(client: Client<Connection>) -> Result<Client<Connection>, String> {
    let greeted = client.greeting_read;
    let mut stream = client.into_inner().map_err(|_| "无法取得 IMAP 加密连接")?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|_| "无法配置 IMAP 读取超时")?;
    let mut client = Client::new(stream);
    client.greeting_read = greeted;
    Ok(client)
}
