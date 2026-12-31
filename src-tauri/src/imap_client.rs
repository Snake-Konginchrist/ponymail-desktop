//! 同步 IMAP 入口。调用方应放到阻塞线程池中执行，避免占用 Tauri 事件循环。
//! 每次操作独立登录，不在账户间共享已选文件夹、凭据或 UID 命名空间。

mod actions;
mod filter;
mod identity;
mod lookup;
mod mailbox;
mod protocol;
mod reader;

use crate::model::{Account, Folder, RawMail};
use imap::{
    Client, ClientBuilder, Connection, ConnectionMode, Session, extensions::idle::SetReadTimeout,
};
use std::{io::ErrorKind, time::Duration};

pub use filter::Filter;
pub use lookup::Found;

type MailSession = Session<Connection>;
const READ_TIMEOUT: Duration = Duration::from_secs(30);

/// 只验证加密连接和登录，既不选择文件夹，也不改变任何邮件标记。
pub fn verify(a: &Account, password: &str) -> Result<(), String> {
    with_session(a, password, |_| Ok(()))
}

/// 返回可选择的文件夹，path 是 IMAP 原始路径，不能用展示名代替。
pub fn folders(a: &Account, password: &str) -> Result<Vec<Folder>, String> {
    with_session(a, password, mailbox::folders)
}

/// offset 表示从最新匹配邮件起跳过的封数，不是页号或 UID。
/// cached 只传当前账户、当前文件夹中已有完整原文的 (UIDVALIDITY, UID)。
/// 返回空 bytes 仅表示沿用该条原文，仍要更新已读和星标；不能覆盖缓存中的 MIME。
/// 本页只要有一个 UID 未取全就返回 Err，不允许上层用部分结果对账。
pub fn fetch(
    a: &Account,
    password: &str,
    folder: &str,
    query: &str,
    offset: u32,
    cached: &[(u32, u32)],
) -> Result<(u32, Vec<RawMail>), String> {
    protocol::check_path(folder)?;
    let criteria = protocol::search(query)?;
    with_session(a, password, |session| {
        reader::page(session, folder, &criteria, offset, cached)
    })
}

/// 只取邮件头的只读搜索，供不使用本地缓存的调用方列出邮件。
pub fn find(
    a: &Account,
    password: &str,
    folder: &str,
    filter: &Filter,
    offset: u32,
    limit: usize,
) -> Result<Found, String> {
    protocol::check_path(folder)?;
    let criteria = filter.criteria()?;
    with_session(a, password, |session| {
        lookup::headers(session, folder, &criteria, offset, limit)
    })
}

/// 只读取一封邮件的原文，不改变已读状态。
pub fn read(
    a: &Account,
    password: &str,
    folder: &str,
    validity: u32,
    uid: u32,
) -> Result<RawMail, String> {
    protocol::check_path(folder)?;
    if validity == 0 || uid == 0 {
        return Err("邮件标识无效，请使用搜索结果返回的标识".into());
    }
    with_session(a, password, |session| {
        lookup::one(session, folder, validity, uid)
    })
}

/// 所有 UID 必须来自同一账户、同一文件夹及同一次 UIDVALIDITY。
/// 即使界面已经做过过滤，也要在连接前验证来自 IPC 的动作和参数。
pub fn apply(
    a: &Account,
    password: &str,
    folder: &str,
    validity: u32,
    uids: &[u32],
    action: &str,
    target: Option<&str>,
) -> Result<(), String> {
    protocol::check_path(folder)?;
    let op = actions::Operation::parse(action, target)?;
    let ids = protocol::batch(uids)?;
    if validity == 0 {
        return Err("缺少有效的 UIDVALIDITY，请刷新文件夹".into());
    }
    with_session(a, password, |session| {
        op.execute(session, folder, validity, &ids)
    })
}

/// 禁止自动协商模式：即使端口不是 993，也严格遵循账户配置。
/// StartTls 会在服务端不支持升级时直接失败；两种模式都使用默认的证书及主机名校验。
fn with_session<T>(
    a: &Account,
    password: &str,
    run: impl FnOnce(&mut MailSession) -> Result<T, String>,
) -> Result<T, String> {
    let host = a.imap_host.trim();
    if host.is_empty() || host.chars().any(char::is_whitespace) || a.imap_port == 0 {
        return Err("IMAP 主机或端口无效".into());
    }
    if [host, &a.login, password]
        .iter()
        .any(|v| v.is_empty() || v.contains(['\r', '\n', '\0']))
    {
        return Err("IMAP 连接或登录参数无效".into());
    }
    let mode = if a.imap_tls {
        ConnectionMode::Tls
    } else {
        ConnectionMode::StartTls
    };
    let client = ClientBuilder::new(host, a.imap_port)
        .mode(mode)
        .connect()
        .map_err(|err| match err {
            imap::Error::StartTlsNotAvailable => "服务器不支持 STARTTLS，已拒绝明文登录",
            _ => "无法建立 IMAP 加密连接，请检查网络、服务器、端口和证书",
        })?;
    let mut client = timed_client(client)?;
    // STARTTLS 前的能力声明不可信，必须以加密后的 CAPABILITY 为准。
    let (disabled, id) = {
        let known = client
            .capabilities()
            .map_err(|err| failure(err, "无法读取 IMAP 登录能力"))?;
        (known.has_str("LOGINDISABLED"), known.has_str("ID"))
    };
    if disabled {
        return Err("服务器已禁止 IMAP LOGIN 登录".into());
    }
    // 服务端的失败文本可能包含命令、账号或邮件正文，不将原始错误传回前端。
    let mut session = client
        .login(&a.login, password)
        .map_err(|(err, _)| failure(err, "IMAP 登录失败，请检查邮箱、授权码及 IMAP 服务设置"))?;
    if id || identity::required(host) {
        identity::send(&mut session)?;
    }
    // 读超时后可能仍有前一条指令的残缺响应。失败时直接释放连接，
    // 不在失去同步的流上再次发送 LOGOUT、额外等待一次超时。
    let result = run(&mut session)?;
    // CLOSE 会清除其他客户端标记删除的邮件。只退出会话；登出失败不能把
    // 已经成功的 MOVE 报成失败，否则调用方重试时可能发生重复操作。
    let _ = session.logout();
    Ok(result)
}

/// imap 3 的构建器不暴露套接字选项；连接后取回同一条已验证的加密流，
/// 在登录前设置每次阻塞读取的超时。问候已由构建器读取，不能再等第二次。
/// 此处不改变握手、证书校验或 STARTTLS 协商，也不是整个同步任务的总时限。
fn timed_client(client: Client<Connection>) -> Result<Client<Connection>, String> {
    let greeted = client.greeting_read;
    let mut stream = client.into_inner().map_err(|_| "无法取得 IMAP 加密连接")?;
    stream
        .set_read_timeout(Some(READ_TIMEOUT))
        .map_err(|_| "无法配置 IMAP 读取超时")?;
    let mut client = Client::new(stream);
    client.greeting_read = greeted;
    Ok(client)
}

/// 不同系统对套接字读取超时的错误码不同。不要把可能含邮件内容的原始错误传给界面。
fn failure(err: imap::Error, fallback: &'static str) -> &'static str {
    match err {
        imap::Error::Io(e) if matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock) => {
            "IMAP 读取超时，请检查网络后重试"
        }
        _ => fallback,
    }
}

/// IDLE 使用独立只读会话，不会抢占用户当前操作的文件夹。
/// 超时也会触发一次对账，弥补休眠或网络切换时漏掉的通知。
pub fn wait_for_change(a: &Account, password: &str) -> Result<bool, String> {
    use imap::types::UnsolicitedResponse;
    with_session(a, password, |session| {
        if !session
            .capabilities()
            .map_err(|_| "无法读取邮箱能力")?
            .has_str("IDLE")
        {
            return Ok(false);
        }
        let count = session
            .examine("INBOX")
            .map_err(|_| "无法监听收件箱")?
            .exists;
        session
            .idle()
            .keepalive(false)
            .timeout(Duration::from_secs(900))
            .wait_while(|event| !matches!(event,UnsolicitedResponse::Exists(n) if n!=count))
            .map_err(|_| "收件箱监听已中断")?;
        Ok(true)
    })
}
