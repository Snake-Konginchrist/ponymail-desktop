//! 阻塞式 SMTP 出站服务。调用方应在阻塞任务中执行，避免占住桌面端的异步线程。
//! 每次操作独立创建传输对象，不在账户之间复用认证连接，也不在此处保存密码。

mod headers;
mod mime;

#[cfg(test)]
mod tests;

use std::{net::IpAddr, time::Duration};

use lettre::{
    SmtpTransport, Transport,
    message::Mailbox,
    transport::smtp::{Error, SmtpTransportBuilder, authentication::Credentials},
};

use crate::model::{Account, Draft};

/// 只验证服务器连接、加密协商和账户认证，不进入邮件投递流程。
pub fn verify(a: &Account, password: &str) -> Result<(), String> {
    let (_, builder) = prepare(a, password)?;
    // lettre 在取得连接时完成 AUTH，随后发送 NOOP。连接失效也可能返回 Ok(false)。
    match builder.build().test_connection() {
        Ok(true) => Ok(()),
        Ok(false) => Err("SMTP 服务器未通过连接检查，请检查服务状态".into()),
        Err(error) => Err(smtp_error(error)),
    }
}

/// 定时入队前复用正式投递的校验，避免无效地址或损坏附件到发送时才被发现。
pub fn validate(a: &Account, draft: &Draft) -> Result<(), String> {
    mime::compose(headers::sender(&a.email, &a.name)?, draft).map(|_| ())
}

/// 成功表示 SMTP 服务器已受理邮件，不代表对方已经收到或阅读。
pub fn send(a: &Account, password: &str, draft: &Draft) -> Result<(), String> {
    if a.id.trim().is_empty() || a.id != draft.account_id {
        return Err("草稿与发件账户不匹配，请重新选择发件账户".into());
    }
    let (sender, builder) = prepare(a, password)?;
    let message = mime::compose(sender, draft)?;

    // 先完成整封邮件的本地校验和编码，再允许建立连接。网络中断时无法确定
    // 服务端是否已接收 DATA，不自动重试，避免把同一封邮件投递两次。
    builder
        .build()
        .send(&message)
        .map(|_| ())
        .map_err(smtp_error)
}

/// 验证和发信共用连接配置。SMTP 登录名可能是工号或域账户，不能用发件地址代替。
fn prepare(a: &Account, password: &str) -> Result<(Mailbox, SmtpTransportBuilder), String> {
    let (sender, credentials) = identity(a, password)?;
    let host = smtp_host(&a.smtp_host)?;
    if a.smtp_port == 0 {
        return Err("SMTP 端口必须在 1 到 65535 之间".into());
    }

    // 加密方式由账户显式指定，不能根据端口猜测。STARTTLS 必须升级成功，
    // 两个分支都保留默认的证书和主机名验证，禁止降级到明文认证。
    let builder = if a.smtp_tls {
        SmtpTransport::relay(host)
    } else {
        SmtpTransport::starttls_relay(host)
    }
    .map_err(smtp_error)?;

    let builder = builder
        .port(a.smtp_port)
        .credentials(credentials)
        .timeout(Some(Duration::from_secs(30)));
    Ok((sender, builder))
}

/// 登录名已由账户层归一化，此处不回退到邮箱。密码两端的空格也可能有意义。
fn identity(a: &Account, password: &str) -> Result<(Mailbox, Credentials), String> {
    let sender = headers::sender(&a.email, &a.name)?;
    if a.login.trim().is_empty() || a.login.contains(char::is_control) {
        return Err("请填写有效的 SMTP 登录名".into());
    }
    if password.trim().is_empty() || password.contains(['\0', '\r', '\n']) {
        return Err("请填写有效的 SMTP 密码或授权码".into());
    }
    Ok((
        sender,
        Credentials::new(a.login.clone(), password.to_owned()),
    ))
}

/// 主机名与端口分开传递；不能把协议前缀、用户信息、路径或额外端口当作 TLS 域名。
fn smtp_host(raw: &str) -> Result<&str, String> {
    headers::check_line(raw, "SMTP 主机")?;
    let host = raw.trim();
    if host.parse::<IpAddr>().is_ok() {
        return Ok(host);
    }
    let valid = host.len() <= 253
        && host.split('.').all(|label| {
            (1..=63).contains(&label.len())
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        });
    if !valid {
        return Err("SMTP 主机应为域名或 IP 地址，不含协议和端口".into());
    }
    Ok(host)
}

/// SMTP 错误原文可能包含服务器回显的收件人（包括密送地址），仅向界面公开状态码。
fn smtp_error(error: Error) -> String {
    if let Some(code) = error.status().map(u16::from) {
        let reason = match code {
            530 | 534 | 535 => "认证失败，请检查账户、授权码及 SMTP 服务是否已开启",
            552 => "已超出服务器的大小或存储限制",
            400..=499 => "服务器暂时无法处理请求，请稍后再试",
            _ => "服务器拒绝了请求，请检查账户权限、收件地址及邮件内容",
        };
        return format!("SMTP {code}：{reason}");
    }
    if error.is_timeout() {
        "SMTP 操作超时，请检查网络和服务器状态".into()
    } else if error.is_tls() {
        "SMTP 加密连接失败，请检查证书、主机名和加密方式".into()
    } else {
        "SMTP 通信失败，请检查网络、主机、端口、加密方式和认证设置".into()
    }
}
