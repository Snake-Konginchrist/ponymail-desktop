//! 把已打通的代理通道接到本机回环端口，供只能自行发起连接的 SMTP 库使用。
//! 端口只监听 127.0.0.1，只接受一次连接。加密由两端完成，这里只转发密文。

use std::{
    io,
    net::{Ipv4Addr, Shutdown, TcpListener, TcpStream},
    thread,
};

pub fn relay(tunnel: TcpStream) -> Result<u16, String> {
    start(tunnel).map_err(|_| "无法建立本机代理通道".into())
}

fn start(tunnel: TcpStream) -> io::Result<u16> {
    // 上传大附件时服务器可能长时间没有应答，超时由 SMTP 库按每次操作控制。
    tunnel.set_read_timeout(None)?;
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    let port = listener.local_addr()?.port();
    thread::spawn(move || {
        let Ok((local, _)) = listener.accept() else {
            return;
        };
        drop(listener);
        let (Ok(local_copy), Ok(tunnel_copy)) = (local.try_clone(), tunnel.try_clone()) else {
            return;
        };
        thread::spawn(move || forward(local_copy, tunnel_copy));
        forward(tunnel, local);
    });
    Ok(port)
}

/// 任意一端断开后同时关闭两端，让另一个方向的线程也能结束。
fn forward(mut from: TcpStream, mut to: TcpStream) {
    let _ = io::copy(&mut from, &mut to);
    let _ = from.shutdown(Shutdown::Both);
    let _ = to.shutdown(Shutdown::Both);
}
