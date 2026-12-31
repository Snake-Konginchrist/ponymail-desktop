//! 后台服务与命令之间的本机连接。首行 JSON 验证令牌并说明用途，之后才是 MCP 消息。

use super::{ensure, state::Home};
use crate::{mcp, readonly::Source};
use serde::{Deserialize, Serialize};
use std::{
    io::{BufRead, BufReader, Write},
    net::{Ipv4Addr, SocketAddr, TcpStream},
    time::{Duration, Instant},
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpStream as Stream},
    time::timeout,
};

const WAIT: Duration = Duration::from_secs(3);
/// 请求首行的上限，避免陌生连接无限占用内存。
const LINE: u64 = 1024;

#[derive(Serialize, Deserialize)]
struct Hello {
    token: String,
    mcp: bool,
}

#[derive(Serialize, Deserialize)]
struct Welcome {
    pid: u32,
}

/// 运行异步任务，得到结果后立即返回。标准输入等阻塞读取无法取消，
/// 等待它们会让命令在服务中断后一直挂起，也看不到错误提示。
pub fn run(task: impl Future<Output = Result<(), String>>) -> Result<(), String> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|_| "无法创建运行环境")?;
    let result = runtime.block_on(task);
    runtime.shutdown_background();
    result
}

/// 只监听回环地址，端口由系统分配。每个调用方独立服务，一个断开不影响其他。
pub async fn listen(home: &Home, source: Source) -> Result<(), String> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))
        .await
        .map_err(|_| "无法监听本机端口")?;
    let port = listener
        .local_addr()
        .map_err(|_| "无法取得本机端口")?
        .port();
    let token = home.publish(port)?;
    loop {
        let (stream, _) = listener.accept().await.map_err(|_| "本机监听已中断")?;
        let (source, token) = (source.clone(), token.clone());
        tokio::spawn(async move {
            if let Err(message) = answer(stream, source, &token).await {
                eprintln!("{message}");
            }
        });
    }
}

async fn answer(stream: Stream, source: Source, token: &str) -> Result<(), String> {
    let (reader, mut writer) = stream.into_split();
    let mut reader = tokio::io::BufReader::new(reader);
    let mut line = String::new();
    let read = timeout(WAIT, (&mut reader).take(LINE).read_line(&mut line)).await;
    if !matches!(read, Ok(Ok(_))) {
        return Ok(());
    }
    // 令牌不符时直接断开，不说明原因。
    let Some(hello) = serde_json::from_str::<Hello>(&line)
        .ok()
        .filter(|hello| hello.token == token)
    else {
        return Ok(());
    };
    let welcome = Welcome {
        pid: std::process::id(),
    };
    let reply = serde_json::to_string(&welcome).map_err(|_| "无法生成应答")? + "\n";
    writer
        .write_all(reply.as_bytes())
        .await
        .map_err(|_| "调用方已断开")?;
    if hello.mcp {
        mcp::serve(source, reader, writer).await?;
    }
    Ok(())
}

/// 确认服务真正可用，而不只是进程存在。
pub fn ping(home: &Home) -> Result<u32, String> {
    connect(home, false).map(|(_, pid)| pid)
}

fn connect(home: &Home, mcp: bool) -> Result<(TcpStream, u32), String> {
    let lost = || "无法连接后台服务".to_owned();
    let endpoint = home.endpoint().ok_or_else(lost)?;
    let address = SocketAddr::from((Ipv4Addr::LOCALHOST, endpoint.port));
    let mut stream = TcpStream::connect_timeout(&address, WAIT).map_err(|_| lost())?;
    stream.set_read_timeout(Some(WAIT)).map_err(|_| lost())?;
    let hello = Hello {
        token: endpoint.token,
        mcp,
    };
    let line = serde_json::to_string(&hello).map_err(|_| lost())? + "\n";
    stream.write_all(line.as_bytes()).map_err(|_| lost())?;
    // 服务端在收到 MCP 消息前只发送这一行，因此缓冲区不会多读后续内容。
    let mut reply = String::new();
    BufReader::new(&stream)
        .read_line(&mut reply)
        .map_err(|_| lost())?;
    let welcome: Welcome = serde_json::from_str(&reply).map_err(|_| lost())?;
    stream.set_read_timeout(None).map_err(|_| lost())?;
    Ok((stream, welcome.pid))
}

/// 把标准输入输出接到后台服务。调用方关闭输入后只结束这次连接，服务继续运行。
pub fn bridge() -> Result<(), String> {
    let home = Home::open()?;
    ensure(&home)?;
    // 服务可能正在自动重启，短暂等待后再报告失败。
    let begin = Instant::now();
    let stream = loop {
        match connect(&home, true) {
            Ok((stream, _)) => break stream,
            Err(_) if begin.elapsed() < Duration::from_secs(10) && home.locked()? => {
                std::thread::sleep(Duration::from_millis(200));
            }
            Err(message) => return Err(format!("{message}，请查看日志：{}", home.log())),
        }
    };
    stream
        .set_nonblocking(true)
        .map_err(|_| "无法使用后台服务连接")?;
    run(async {
        let stream = Stream::from_std(stream).map_err(|_| "无法使用后台服务连接")?;
        let (mut reader, mut writer) = stream.into_split();
        let mut output = tokio::io::stdout();
        let mut input = tokio::spawn(async move {
            let _ = tokio::io::copy(&mut tokio::io::stdin(), &mut writer).await;
            let _ = writer.shutdown().await;
        });
        tokio::select! {
            _ = tokio::io::copy(&mut reader, &mut output) => {
                Err("与后台服务的连接已中断，服务可能已停止或正在重启，请重新连接".to_owned())
            }
            _ = &mut input => {
                // 输入结束后仍要送完已经在处理的应答。
                let _ = timeout(Duration::from_secs(60), tokio::io::copy(&mut reader, &mut output)).await;
                Ok(())
            }
        }
    })
}
