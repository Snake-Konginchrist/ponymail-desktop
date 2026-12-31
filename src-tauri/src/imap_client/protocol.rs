//! 只负责协议参数和边界计算，不依赖网络，方便离线测试。

pub const PAGE_SIZE: usize = 50;

/// 文件夹作为独立参数交给 imap 库引用，不能预先加引号或裁剪有意义的空格。
pub fn check_path(path: &str) -> Result<(), String> {
    if path.trim().is_empty() || path.chars().any(char::is_control) {
        return Err("无效的 IMAP 文件夹路径".into());
    }
    Ok(())
}

/// UID SEARCH 接受完整的条件表达式，库不会替调用方转义其中的用户输入。
/// 必须先处理反斜杠，保证用户文本始终位于同一个 quoted string 内。
pub fn search(query: &str) -> Result<String, String> {
    if query.chars().any(char::is_control) {
        return Err("搜索内容不能包含控制字符".into());
    }
    let text = query.trim();
    if text.is_empty() {
        return Ok("UNDELETED".into());
    }
    let escaped = text.replace('\\', "\\\\").replace('"', "\\\"");
    if escaped.len() > 1800 {
        return Err("搜索内容过长，请缩短关键词".into());
    }
    let charset = if text.is_ascii() {
        ""
    } else {
        "CHARSET UTF-8 "
    };
    Ok(format!(
        r#"{charset}UNDELETED OR FROM "{escaped}" SUBJECT "{escaped}""#
    ))
}

/// 缺失、失效的 UIDVALIDITY 均不能当成 0 继续使用。文件夹重建后，相同的
/// UID 可能已属于另一封邮件，必须先同步新的 UID 命名空间再允许修改。
pub fn validity(actual: Option<u32>, expected: Option<u32>) -> Result<u32, String> {
    let value = actual
        .filter(|v| *v != 0)
        .ok_or("服务器未返回有效的 UIDVALIDITY")?;
    if expected.is_some_and(|v| value != v) {
        return Err("文件夹 UIDVALIDITY 已变化，请刷新后重新选择邮件".into());
    }
    Ok(value)
}

/// SEARCH 的结果是无序集合。按 UID 降序取页，不能用最大 UID 减 offset，
/// 因为已删除的邮件及不匹配的邮件都会使 UID 出现空洞。
pub fn latest(mut ids: Vec<u32>, offset: u32) -> Vec<u32> {
    ids.sort_unstable_by(|a, b| b.cmp(a));
    ids.into_iter()
        .skip(offset as usize)
        .take(PAGE_SIZE)
        .collect()
}

/// 不接受客户端传入的范围表达式或通配符，防止把单封操作扩大到整个邮箱。
pub fn batch(uids: &[u32]) -> Result<Vec<u32>, String> {
    if uids.is_empty() || uids.contains(&0) {
        return Err("请选择具有有效 UID 的邮件".into());
    }
    let mut ids = uids.to_vec();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

pub fn uid_set(ids: &[u32]) -> String {
    ids.iter().map(u32::to_string).collect::<Vec<_>>().join(",")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_is_quoted_and_cannot_append_commands() {
        assert_eq!(search("  ").unwrap(), "UNDELETED");
        assert_eq!(
            search(r#"张"三\四"#).unwrap(),
            r#"CHARSET UTF-8 UNDELETED OR FROM "张\"三\\四" SUBJECT "张\"三\\四""#
        );
        assert!(search("a\r\nA2 LOGOUT").is_err());
        assert!(search("\0").is_err());
        assert!(check_path("INBOX\n").is_err());
    }

    #[test]
    fn newest_first_across_gaps_and_short_last_page() {
        let ids: Vec<u32> = (1..=53).map(|n| n * 3).collect();
        let first = latest(ids.clone(), 0);
        assert_eq!(first.len(), 50);
        assert_eq!((first[0], first[49]), (159, 12));
        assert_eq!(latest(ids.clone(), 50), vec![9, 6, 3]);
        assert!(latest(ids, u32::MAX).is_empty());
    }

    #[test]
    fn reject_stale_or_unknown_namespace() {
        assert_eq!(validity(Some(8), Some(8)).unwrap(), 8);
        assert!(validity(Some(9), Some(8)).is_err());
        assert!(validity(None, None).is_err());
        assert!(validity(Some(0), None).is_err());
    }

    #[test]
    fn batch_contains_only_explicit_positive_ids() {
        assert!(batch(&[]).is_err());
        assert!(batch(&[1, 0, 3]).is_err());
        assert_eq!(uid_set(&batch(&[9, 3, 9]).unwrap()), "3,9");
    }
}
