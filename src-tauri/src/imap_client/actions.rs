//! 只允许增减指定标记或原生 UID MOVE，不标记永久删除，也不清理其他邮件。
use super::{Folder, MailSession, mailbox, protocol};

#[derive(Debug, PartialEq)]
pub(super) enum Operation<'a> {
    Flags(&'static str),
    Special(&'static str),
    Move(&'a str),
}

impl<'a> Operation<'a> {
    /// STORE 的 flags 参数由库原样拼接，必须完全来自静态白名单。
    pub(super) fn parse(action: &str, target: Option<&'a str>) -> Result<Self, String> {
        Ok(match action {
            "read" => Self::Flags(r"+FLAGS.SILENT (\Seen)"),
            "unread" => Self::Flags(r"-FLAGS.SILENT (\Seen)"),
            "star" => Self::Flags(r"+FLAGS.SILENT (\Flagged)"),
            "unstar" => Self::Flags(r"-FLAGS.SILENT (\Flagged)"),
            "trash" => Self::Special("trash"),
            "archive" => Self::Special("archive"),
            "move" => {
                let path = target.ok_or("请选择目标文件夹")?;
                protocol::check_path(path)?;
                Self::Move(path)
            }
            _ => return Err("不支持的 IMAP 邮件操作".into()),
        })
    }

    pub(super) fn execute(
        &self,
        session: &mut MailSession,
        path: &str,
        validity: u32,
        ids: &[u32],
    ) -> Result<(), String> {
        // 在 SELECT 之前完成目标解析。不能在检查 UIDVALIDITY 后另选目标
        // 文件夹，否则后续 UID 指令可能误操作目标中恰好同号的邮件。
        let destination = if matches!(self, Self::Flags(_)) {
            None
        } else {
            let caps = session
                .capabilities()
                .map_err(|_| "无法检查 IMAP 移动能力")?;
            if !caps.has_str("MOVE") && !caps.has_str("IMAP4rev2") {
                return Err("服务器不支持 UID MOVE，为避免误删已取消操作".into());
            }
            Some(self.destination(path, &mailbox::list(session)?)?)
        };

        let selected = session.select(path).map_err(|_| "无法打开待修改的文件夹")?;
        protocol::validity(selected.uid_validity, Some(validity))?;
        if selected.is_read_only {
            return Err("当前文件夹只读，不能修改邮件".into());
        }

        // 每组最多 100 个十进制 UID，避免超过服务器命令长度限制。断线后
        // 无法推断最后一组是否已生效，不能自动重试或者宣称整批已回滚。
        for chunk in ids.chunks(100) {
            let set = protocol::uid_set(chunk);
            let result = match (self, &destination) {
                (Self::Flags(flags), _) => session.uid_store(set, *flags).map(|_| ()),
                (_, Some(target)) => session.uid_mv(set, target),
                _ => return Err("未确定移动目标".into()),
            };
            result.map_err(|_| "IMAP 操作未能确认全部成功，请刷新文件夹后核对")?;
        }
        Ok(())
    }

    /// 删除和归档只认服务端目录，不接受外部传入的替代路径。
    /// 如果有多个同类目录，宁可请用户明确指定移动目标，也不猜测。
    fn destination(&self, source: &str, boxes: &[Folder]) -> Result<String, String> {
        let mut candidates = boxes.iter().filter(|entry| match self {
            Self::Move(path) => same(&entry.path, path),
            Self::Special(kind) => entry.kind == *kind,
            Self::Flags(_) => false,
        });
        let dest = candidates
            .next()
            .ok_or("未找到对应的目标文件夹，请刷新文件夹列表")?;
        if candidates.next().is_some() {
            return Err("存在多个候选文件夹，请使用移动操作明确指定目标".into());
        }
        if same(source, &dest.path) {
            return Err("邮件已在目标文件夹中".into());
        }
        Ok(dest.path.clone())
    }
}

/// IMAP 仅保证 INBOX 大小写不敏感，不能将 Work 和 work 合并。
fn same(a: &str, b: &str) -> bool {
    a == b || (a.eq_ignore_ascii_case("INBOX") && b.eq_ignore_ascii_case("INBOX"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn trash(path: &str) -> Folder {
        Folder {
            path: path.into(),
            name: path.into(),
            kind: "trash".into(),
            unread: 0,
        }
    }

    #[test]
    fn only_known_actions_and_valid_targets() {
        assert!(Operation::parse("expunge", None).is_err());
        assert!(Operation::parse("move", None).is_err());
        assert!(Operation::parse("move", Some("x\r\nNOOP")).is_err());
        assert_eq!(
            Operation::parse("unstar", None).unwrap(),
            Operation::Flags(r"-FLAGS.SILENT (\Flagged)")
        );
        assert!(same("INBOX", "inbox"));
        assert!(!same("Work", "work"));
    }

    #[test]
    fn trash_never_falls_back_to_permanent_deletion() {
        let op = Operation::parse("trash", Some("Other")).unwrap();
        assert!(op.destination("INBOX", &[]).is_err());
        assert!(op.destination("A", &[trash("A")]).is_err());
        assert!(op.destination("INBOX", &[trash("A"), trash("B")]).is_err());
        assert_eq!(op.destination("INBOX", &[trash("Bin")]).unwrap(), "Bin");
    }
}
