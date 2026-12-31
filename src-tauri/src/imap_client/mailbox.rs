//! 将服务器的可选邮箱映射为文件夹。显示名和可回传的 IMAP 路径严格分开。
use super::{Folder, MailSession, protocol};
use base64::{Engine, engine::general_purpose::STANDARD_NO_PAD};
use imap::types::Name;

pub(super) fn folders(session: &mut MailSession) -> Result<Vec<Folder>, String> {
    let mut boxes = list(session)?;
    for entry in &mut boxes {
        // SELECT/EXAMINE 的 UNSEEN 是第一封未读邮件的序号，只有 STATUS
        // 中的 UNSEEN 才表示总数。查询失败时不能谎报所有邮件均已读。
        entry.unread = session
            .status(&entry.path, "(UNSEEN)")
            .map_err(|_| "无法获取 IMAP 文件夹未读数")?
            .unseen
            .ok_or("服务器未返回文件夹未读数")?;
    }
    Ok(boxes)
}

/// 移动前也用 LIST 确认目标存在，但不额外请求所有文件夹的未读数。
pub(super) fn list(session: &mut MailSession) -> Result<Vec<Folder>, String> {
    let names = session
        .list(Some(""), Some("*"))
        .map_err(|_| "读取 IMAP 文件夹列表失败")?;
    let mut boxes = Vec::new();
    for item in names.iter() {
        if item.name().is_empty() || has(item, "NoSelect") {
            continue;
        }
        let path = item.name();
        protocol::check_path(path)?;
        let leaf = item
            .delimiter()
            .filter(|d| !d.is_empty())
            .and_then(|d| path.rsplit_once(d))
            .map_or(path, |(_, name)| name);
        let name = display_name(leaf);
        let kind = if path.eq_ignore_ascii_case("INBOX") {
            "inbox"
        } else if let Some(kind) = special(item) {
            kind
        } else if leaf == path
            || path.strip_suffix(leaf).is_some_and(|prefix| {
                prefix
                    .trim_end_matches(item.delimiter().unwrap_or("/"))
                    .eq_ignore_ascii_case("INBOX")
            })
        {
            // 没有 SPECIAL-USE 的老服务器只匹配顶层或 INBOX 直属目录，
            // 防止误把项目下名为 Trash 的普通子文件夹当成全局垃圾箱。
            by_name(&name)
        } else {
            "custom"
        };
        boxes.push(Folder {
            path: path.to_owned(),
            name,
            kind: kind.into(),
            unread: 0,
        });
    }
    boxes.sort_by_key(|folder| folder.kind != "inbox");
    Ok(boxes)
}

/// imap 3.0.0-alpha.15 没有重导出 imap-proto 的 NameAttribute 类型。
/// 将版本相关的枚举名判断集中在这里，严格匹配单个变体，不搜索路径子串。
fn has(item: &Name<'_>, variant: &str) -> bool {
    item.attributes()
        .iter()
        .any(|attr| format!("{attr:?}") == variant)
}

fn special(item: &Name<'_>) -> Option<&'static str> {
    [
        ("Trash", "trash"),
        ("Archive", "archive"),
        ("Sent", "sent"),
        ("Drafts", "drafts"),
        ("Junk", "junk"),
        ("All", "all"),
        ("Flagged", "flagged"),
    ]
    .into_iter()
    .find_map(|(attr, kind)| has(item, attr).then_some(kind))
}

fn by_name(name: &str) -> &'static str {
    match name.to_ascii_lowercase().as_str() {
        "archive" | "archives" | "归档" | "存档" | "封存" => "archive",
        "trash" | "deleted" | "deleted items" | "deleted messages" | "已删除" | "废纸篓"
        | "回收站" => "trash",
        "sent" | "sent items" | "sent messages" | "已发送" | "已发邮件" => "sent",
        "draft" | "drafts" | "草稿" | "草稿箱" => "drafts",
        "junk" | "spam" | "junk email" | "垃圾邮件" | "垃圾箱" => "junk",
        _ => "custom",
    }
}

/// IMAP4rev1 的 modified UTF-7：&- 代表 &，其余 &...- 片段为大端
/// UTF-16 的无填充 Base64，斜杠被逗号替换。损坏的片段保留原始文字。
fn display_name(mut input: &str) -> String {
    let mut output = String::new();
    while let Some((plain, tail)) = input.split_once('&') {
        let Some((block, rest)) = tail.split_once('-') else {
            break;
        };
        output.push_str(plain);
        if block.is_empty() {
            output.push('&');
        } else if let Some(decoded) = decode_block(block) {
            output.push_str(&decoded);
        } else {
            output.push('&');
            output.push_str(block);
            output.push('-');
        }
        input = rest;
    }
    output.push_str(input);
    output
}

fn decode_block(block: &str) -> Option<String> {
    let bytes = STANDARD_NO_PAD.decode(block.replace(',', "/")).ok()?;
    let (pairs, tail) = bytes.as_chunks::<2>();
    if !tail.is_empty() {
        return None;
    }
    let units: Vec<_> = pairs.iter().copied().map(u16::from_be_bytes).collect();
    String::from_utf16(&units)
        .ok()
        .filter(|s| !s.chars().any(char::is_control))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_decodes_only_valid_modified_utf7_blocks() {
        assert_eq!(display_name("R&-D &U,BTFw-"), "R&D 台北");
        assert_eq!(display_name("raw&!-"), "raw&!-");
        assert_eq!(display_name("收件箱"), "收件箱");
    }

    #[test]
    fn junk_is_not_a_deletion_destination() {
        assert_eq!(by_name("垃圾邮件"), "junk");
        assert_eq!(by_name("Deleted Items"), "trash");
        assert_eq!(by_name("Trash backup"), "custom");
    }
}
