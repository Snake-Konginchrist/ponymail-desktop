//! 经 HTTP 或 SOCKS5 代理建立到目标服务器的 TCP 通道，不关心通道里传输什么。
//! 目标域名交给代理解析，本机不查询 DNS。错误信息不含代理地址、用户名和密码。

mod relay;
pub use relay::relay;

use crate::model::{Proxy, ProxyKind};
use base64::{Engine, engine::general_purpose::STANDARD};
use std::{
    io::{Read, Write},
    net::{IpAddr, TcpStream, ToSocketAddrs},
    time::Duration,
};

const WAIT: Duration = Duration::from_secs(20);
/// HTTP 应答头的上限，避免异常的代理无限占用内存。
const HEAD: usize = 16 * 1024;
const BROKEN: &str = "代理服务器没有正确应答，请检查代理类型、地址和端口";
const DENIED: &str = "代理拒绝了连接，请检查代理用户名和密码";
const UNREACHABLE: &str = "代理无法连接到邮箱服务器";

pub fn open(proxy: &Proxy, password: &str, host: &str, port: u16) -> Result<TcpStream, String> {
    check(proxy)?;
    let mut stream = dial(proxy)?;
    stream
        .set_read_timeout(Some(WAIT))
        .and_then(|()| stream.set_write_timeout(Some(WAIT)))
        .map_err(|_| "无法配置代理连接超时")?;
    match proxy.kind {
        ProxyKind::Http => http(&mut stream, &proxy.user, password, host, port)?,
        ProxyKind::Socks5 => socks(&mut stream, &proxy.user, password, host, port)?,
    }
    // 读取超时由上层按用途重新设置，写入恢复为与直连一致。
    stream
        .set_write_timeout(None)
        .map_err(|_| "无法配置代理连接超时")?;
    Ok(stream)
}

/// 界面之外的入口也会用到保存的配置，因此不能只依赖表单校验。
pub fn check(proxy: &Proxy) -> Result<(), String> {
    let host = proxy.host.as_str();
    if host.is_empty()
        || proxy.port == 0
        || host.contains(['/', '@'])
        || host.chars().any(|c| c.is_whitespace() || c.is_control())
    {
        return Err("代理地址或端口无效，地址不包含协议和端口".into());
    }
    let user = proxy.user.as_str();
    if user.len() > 255
        || user.chars().any(char::is_control)
        || (proxy.kind == ProxyKind::Http && user.contains(':'))
    {
        return Err("代理用户名无效".into());
    }
    Ok(())
}

fn dial(proxy: &Proxy) -> Result<TcpStream, String> {
    (proxy.host.as_str(), proxy.port)
        .to_socket_addrs()
        .map_err(|_| "找不到代理服务器，请检查代理地址")?
        .find_map(|address| TcpStream::connect_timeout(&address, WAIT).ok())
        .ok_or_else(|| "无法连接代理服务器，请检查代理地址、端口以及代理是否已启动".into())
}

fn send(stream: &mut TcpStream, bytes: &[u8]) -> Result<(), String> {
    stream.write_all(bytes).map_err(|_| BROKEN.into())
}

fn receive<const N: usize>(stream: &mut TcpStream) -> Result<[u8; N], String> {
    let mut bytes = [0; N];
    stream.read_exact(&mut bytes).map_err(|_| BROKEN)?;
    Ok(bytes)
}

fn http(
    stream: &mut TcpStream,
    user: &str,
    password: &str,
    host: &str,
    port: u16,
) -> Result<(), String> {
    let target = match host.parse::<IpAddr>() {
        Ok(IpAddr::V6(ip)) => format!("[{ip}]:{port}"),
        _ => format!("{host}:{port}"),
    };
    let mut request = format!("CONNECT {target} HTTP/1.1\r\nHost: {target}\r\n");
    if !user.is_empty() {
        let token = STANDARD.encode(format!("{user}:{password}"));
        request += &format!("Proxy-Authorization: Basic {token}\r\n");
    }
    send(stream, (request + "\r\n").as_bytes())?;
    // 逐字节读到空行为止。多读的内容属于邮箱服务器，丢掉后连接就无法使用。
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= HEAD {
            return Err(BROKEN.into());
        }
        head.push(receive::<1>(stream)?[0]);
    }
    let head = String::from_utf8_lossy(&head);
    let mut words = head.split_ascii_whitespace();
    if !words.next().is_some_and(|word| word.starts_with("HTTP/1.")) {
        return Err(BROKEN.into());
    }
    match words.next().and_then(|code| code.parse::<u16>().ok()) {
        Some(200..=299) => Ok(()),
        Some(401 | 403 | 407) => Err(DENIED.into()),
        Some(_) => Err(UNREACHABLE.into()),
        None => Err(BROKEN.into()),
    }
}

/// SOCKS5（RFC 1928）及用户名密码认证（RFC 1929）。
fn socks(
    stream: &mut TcpStream,
    user: &str,
    password: &str,
    host: &str,
    port: u16,
) -> Result<(), String> {
    let methods: &[u8] = if user.is_empty() {
        &[5, 1, 0]
    } else {
        &[5, 2, 0, 2]
    };
    send(stream, methods)?;
    match receive(stream)? {
        [5, 0] => {}
        [5, 2] if !user.is_empty() => {
            let mut request = vec![1];
            for text in [user, password] {
                request.push(u8::try_from(text.len()).map_err(|_| "代理用户名或密码过长")?);
                request.extend(text.as_bytes());
            }
            send(stream, &request)?;
            if receive::<2>(stream)?[1] != 0 {
                return Err(DENIED.into());
            }
        }
        [5, _] => return Err(DENIED.into()),
        _ => return Err(BROKEN.into()),
    }
    let mut request = vec![5, 1, 0];
    match host.parse::<IpAddr>() {
        Ok(IpAddr::V4(ip)) => {
            request.push(1);
            request.extend(ip.octets());
        }
        Ok(IpAddr::V6(ip)) => {
            request.push(4);
            request.extend(ip.octets());
        }
        Err(_) => {
            request.push(3);
            request.push(u8::try_from(host.len()).map_err(|_| "邮箱服务器地址过长")?);
            request.extend(host.as_bytes());
        }
    }
    request.extend(port.to_be_bytes());
    send(stream, &request)?;
    let [version, reply, _, kind] = receive(stream)?;
    match (version, reply) {
        (5, 0) => {}
        (5, 2) => return Err(DENIED.into()),
        (5, _) => return Err(UNREACHABLE.into()),
        _ => return Err(BROKEN.into()),
    }
    // 绑定地址没有用处，但必须读完，否则会混进邮箱服务器的数据。
    let rest = match kind {
        1 => 4,
        3 => usize::from(receive::<1>(stream)?[0]),
        4 => 16,
        _ => return Err(BROKEN.into()),
    } + 2;
    stream
        .read_exact(&mut vec![0; rest])
        .map_err(|_| BROKEN.into())
}

#[cfg(test)]
mod tests;
