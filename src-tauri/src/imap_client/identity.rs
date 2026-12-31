//! IMAP ID（RFC 2971）。网易邮箱要求先表明客户端身份，否则打开文件夹时返回 Unsafe Login。
use super::{MailSession, failure};

/// 网易的个人域名都由这几组主机提供服务。它们不一定在能力列表里声明 ID，因此按主机判断。
pub(super) fn required(host: &str) -> bool {
    let host = host.trim().trim_end_matches('.').to_ascii_lowercase();
    ["163.com", "126.com", "yeah.net", "netease.com"]
        .iter()
        .any(|domain| {
            host.strip_suffix(domain)
                .is_some_and(|prefix| prefix.is_empty() || prefix.ends_with('.'))
        })
}

/// 必须在登录之后、任何 SELECT / EXAMINE / STATUS 之前调用。
/// 只发送应用名称和版本，不包含账户或设备信息。返回服务器是否接受。
/// 被拒绝时仍可继续，但调用方必须给出提示，不能当作成功。
pub(super) fn send(session: &mut MailSession) -> Result<bool, String> {
    let command = format!(
        r#"ID ("name" "Pony Mail" "version" "{}" "vendor" "Pony Mail")"#,
        env!("CARGO_PKG_VERSION")
    );
    match session.run_command_and_check_ok(command) {
        Ok(()) => Ok(true),
        Err(imap::Error::No(_) | imap::Error::Bad(_)) => Ok(false),
        Err(err) => Err(failure(err, "发送 IMAP 客户端标识失败").into()),
    }
}

#[cfg(test)]
mod tests {
    use super::super::reader::tests::login;
    use super::*;

    #[test]
    fn netease_hosts_are_matched_by_whole_domain() {
        for host in [
            "imap.163.com",
            "IMAP.126.com",
            "imap.yeah.net",
            "imaphz.qiye.163.com",
        ] {
            assert!(required(host));
        }
        for host in ["imap.qq.com", "imap.not163.com", "163.com.example.org"] {
            assert!(!required(host));
        }
    }

    #[test]
    fn id_is_sent_before_a_folder_is_opened() {
        for (reply, accepted) in [
            ("* ID (\"name\" \"x\")\r\na2 OK id\r\n", true),
            ("a2 NO denied\r\n", false),
            ("a2 BAD unknown\r\n", false),
        ] {
            let (mut client, trace) = login(&format!(
                "a1 OK logged in\r\n{reply}* 1 EXISTS\r\na3 OK [READ-ONLY] opened\r\n"
            ));
            assert_eq!(send(&mut client).unwrap(), accepted);
            client.examine("INBOX").unwrap();
            let commands = String::from_utf8(trace.lock().unwrap().commands.clone()).unwrap();
            let id = commands.find("a2 ID (\"name\" \"Pony Mail\"").unwrap();
            assert!(id < commands.find("EXAMINE").unwrap());
        }
    }
}
