//! 同步的最小提交单位是一页。只有每个预期 UID 都有可用结果，才能交给上层对账。
use super::{MailSession, RawMail, failure, protocol};
use imap::types::{Flag, UnsolicitedResponse};
use std::collections::{HashMap, HashSet};

#[cfg(test)]
pub(super) mod tests;

const INCOMPLETE: &str = "IMAP 返回不完整或文件夹已变化，已取消本次同步，请刷新重试";

/// 每次 FETCH 只取一种内容，标记始终一起返回。
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Part {
    Flags,
    Header,
    Full,
}

pub(super) fn page(
    session: &mut MailSession,
    path: &str,
    criteria: &str,
    offset: u32,
    cached: &[(u32, u32)],
) -> Result<(u32, Vec<RawMail>), String> {
    let mailbox = session
        .examine(path)
        .map_err(|e| failure(e, "无法只读打开 IMAP 文件夹"))?;
    let validity = protocol::validity(mailbox.uid_validity, None)?;
    let ids = page_ids(session, criteria, offset, mailbox.exists)?;
    if ids.is_empty() {
        check_changes(session, mailbox.exists)?;
        return Ok((validity, Vec::new()));
    }

    // 相同 UID 在文件夹重建后可以代表另一封邮件。仅索引当前页，避免缓存
    // 很多页时再复制一份所有 UID 的集合，也不要求调用方预排序或去重。
    let requested: HashSet<_> = ids.iter().copied().collect();
    let reusable: HashSet<_> = cached
        .iter()
        .filter_map(|&(generation, uid)| {
            (generation == validity && requested.contains(&uid)).then_some(uid)
        })
        .collect();
    let (hits, misses): (Vec<_>, Vec<_>) =
        ids.iter().copied().partition(|id| reusable.contains(id));

    let mut rows = HashMap::with_capacity(ids.len());
    // 命中的元数据一次取完；未命中仍分批读取，避免同时驻留 50 封大附件的解析缓冲区。
    if !hits.is_empty() {
        fetch_batch(session, &hits, Part::Flags, &mut rows)?;
        check_changes(session, mailbox.exists)?;
    }
    for batch in misses.chunks(10) {
        fetch_batch(session, batch, Part::Full, &mut rows)?;
        check_changes(session, mailbox.exists)?;
    }

    // 服务器可以乱序返回，也可能在两条指令之间移除邮件。按原始请求逐个
    // 取出而非只比较数量，重复响应或其他 UID 的通知无法填补缺口。
    let messages = ids
        .into_iter()
        .map(|uid| rows.remove(&uid).ok_or(INCOMPLETE))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((validity, messages))
}

/// 首页对账可能删除本地旧记录，必须区分真正的空目录、标记待删除的邮件
/// 和只有命令完成标记却缺少 SEARCH 数据的异常响应。
fn page_ids(
    session: &mut MailSession,
    criteria: &str,
    offset: u32,
    exists: u32,
) -> Result<Vec<u32>, String> {
    let reconcile = offset == 0 && criteria == "UNDELETED";
    if offset >= exists {
        if reconcile {
            // 缺失 EXISTS 时库也会给出 0，uid_search 同样无法区分缺失响应和空集。
            // 命令固定，不拼接用户输入。只接受明确的空 SEARCH，不凭默认值清空缓存。
            let response = session
                .run_command_and_read_response("UID SEARCH ALL")
                .map_err(|e| failure(e, "无法确认 IMAP 文件夹是否为空"))?;
            if !response.trim_ascii().eq_ignore_ascii_case(b"* SEARCH") {
                return Err(INCOMPLETE.into());
            }
        }
        return Ok(Vec::new());
    }

    let matches = session
        .uid_search(criteria)
        .map_err(|e| failure(e, "IMAP 服务端搜索失败"))?;
    let count = exists as usize;
    if matches.contains(&0) || matches.len() > count {
        return Err(INCOMPLETE.into());
    }
    // EXISTS 包含带 \Deleted 标记的邮件。仅在无过滤首页数量不符时追加一次
    // 查询；两个不相交的集合必须正好覆盖整个文件夹，不能把截断的列表当成末页。
    if reconcile && matches.len() < count {
        let deleted = session
            .uid_search("DELETED")
            .map_err(|e| failure(e, "无法核对 IMAP 邮件数量"))?;
        if deleted.contains(&0)
            || deleted.len() != count - matches.len()
            || !matches.is_disjoint(&deleted)
        {
            return Err(INCOMPLETE.into());
        }
    }
    check_changes(session, exists)?;
    Ok(protocol::latest(matches.into_iter().collect(), offset))
}

fn check_changes(session: &mut MailSession, exists: u32) -> Result<(), String> {
    for change in session.take_all_unsolicited() {
        match change {
            UnsolicitedResponse::Expunge(_)
            | UnsolicitedResponse::Vanished { .. }
            | UnsolicitedResponse::Bye { .. } => return Err(INCOMPLETE.into()),
            UnsolicitedResponse::Exists(n) if n != exists => return Err(INCOMPLETE.into()),
            _ => {}
        }
    }
    Ok(())
}

pub(super) fn fetch_batch(
    session: &mut MailSession,
    batch: &[u32],
    part: Part,
    rows: &mut HashMap<u32, RawMail>,
) -> Result<(), String> {
    // EXAMINE + PEEK 双重确保读取原文不会修改已读状态。缓存命中绝不请求正文。
    let fields = match part {
        Part::Flags => "(UID FLAGS)",
        Part::Header => "(UID FLAGS BODY.PEEK[HEADER])",
        Part::Full => "(UID FLAGS BODY.PEEK[])",
    };
    let fetched = session
        .uid_fetch(protocol::uid_set(batch), fields)
        .map_err(|e| failure(e, "获取 IMAP 邮件失败"))?;
    for item in fetched.iter() {
        let Some(uid) = item.uid else {
            continue;
        };
        // 后续批次也可能夹带上一批的标记变化，尤其是已取回的邮件被删除。
        // 只接纳已存在记录的更新，不能让提前到达的通知填充尚未请求的 UID。
        let requested = batch.contains(&uid);
        if !requested && !rows.contains_key(&uid) {
            continue;
        }
        let flags = item.flags();
        if flags.contains(&Flag::Deleted) {
            return Err(INCOMPLETE.into());
        }
        // 同一封邮件可能还有单独的 FLAGS 通知。更新标记时保留已经下载的正文；
        // 若最终仍未取得原文，不能用空向量伪装成缓存命中。
        let row = rows.entry(uid).or_insert_with(|| RawMail {
            uid,
            read: false,
            starred: false,
            bytes: Vec::new(),
        });
        row.read = flags.contains(&Flag::Seen);
        row.starred = flags.contains(&Flag::Flagged);
        let bytes = match part {
            Part::Flags => None,
            Part::Header => item.header(),
            Part::Full => item.body(),
        };
        if requested && let Some(body) = bytes.filter(|b| !b.is_empty()) {
            row.bytes = body.to_vec();
        }
    }
    // 失败即停止，避免在已知本页不可用时继续下载后面的附件。
    if batch.iter().any(|uid| {
        rows.get(uid)
            .is_none_or(|row| part != Part::Flags && row.bytes.is_empty())
    }) {
        return Err(INCOMPLETE.into());
    }
    Ok(())
}
