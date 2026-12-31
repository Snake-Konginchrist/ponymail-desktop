use super::*;

pub(super) fn keys(db: &Connection, id: &str, folder: &str) -> Reply<Vec<(u32, u32)>> {
    let mut stmt = db
        .prepare("SELECT validity,uid FROM mail WHERE account=? AND folder=? AND length(raw)>0")
        .map_err(db_error)?;
    stmt.query_map(params![id, folder], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(db_error)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(db_error)
}

pub(super) fn merge(
    db: &mut Connection,
    id: &str,
    folder: &str,
    validity: u32,
    rows: Vec<RawMail>,
    first: bool,
) -> Reply<Vec<Summary>> {
    let tx = db.transaction().map_err(db_error)?;
    tx.execute(
        "DELETE FROM mail WHERE account=? AND folder=? AND validity<>?",
        params![id, folder, validity],
    )
    .map_err(db_error)?;
    let mut result = Vec::new();
    // 用服务器返回的 UID 集合对账。翻页和关键词搜索都不是完整快照，不得清除其他缓存。
    if first {
        let low = if rows.len() < 50 {
            0
        } else {
            rows.iter().map(|r| r.uid).min().unwrap_or_default()
        };
        let ids: Vec<_> = rows.iter().map(|r| r.uid).collect();
        tx.execute(
            "DELETE FROM mail WHERE account=? AND folder=? AND uid>=?
          AND uid NOT IN (SELECT value FROM json_each(?))",
            params![id, folder, low, encode(&ids)?],
        )
        .map_err(db_error)?;
    }
    for row in rows {
        // 命中缓存时只更新标记。若期间缓存已被清理，回滚整页，下次重新下载。
        if row.bytes.is_empty() {
            let (key, json): (i64, String) = tx
                .query_row(
                    "SELECT id,summary FROM mail
              WHERE account=? AND folder=? AND validity=? AND uid=?",
                    params![id, folder, validity, row.uid],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(|_| "邮件缓存在同步期间变化，请刷新")?;
            let mut saved: Summary = decode(&json)?;
            saved.id = key;
            saved.read = row.read;
            saved.starred = row.starred;
            tx.execute(
                "UPDATE mail SET summary=? WHERE id=?",
                params![encode(&saved)?, key],
            )
            .map_err(db_error)?;
            result.push(saved);
            continue;
        }
        let mut mail = mime::summary(&row, id, folder)?;
        mail.id = tx
            .query_row(
                "INSERT INTO mail(account,folder,validity,uid,date,summary,raw)
           VALUES(?,?,?,?,?,?,?) ON CONFLICT(account,folder,validity,uid)
           DO UPDATE SET summary=excluded.summary,date=excluded.date,raw=excluded.raw RETURNING id",
                params![
                    id,
                    folder,
                    validity,
                    row.uid,
                    mail.date,
                    encode(&mail)?,
                    row.bytes
                ],
                |r| r.get(0),
            )
            .map_err(db_error)?;
        result.push(mail);
    }
    tx.commit().map_err(db_error)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn sample(uid: u32) -> RawMail {
        RawMail {
            uid,
            read: false,
            starred: false,
            bytes: b"Subject: test\r\n\r\nbody".to_vec(),
        }
    }
    #[test]
    fn cache_keeps_local_identity_scoped_and_reuses_raw() {
        let file = std::env::temp_dir().join(format!("{}.sqlite", uuid::Uuid::new_v4()));
        let store = Store(file.clone());
        store.init().unwrap();
        let mut db = store.open().unwrap();
        db.execute_batch("INSERT INTO accounts VALUES ('a','a','{}'),('b','b','{}')")
            .unwrap();
        let initial = merge(&mut db, "a", "INBOX", 1, vec![sample(3)], true).unwrap()[0].id;
        let other = merge(&mut db, "b", "INBOX", 1, vec![sample(3)], true).unwrap()[0].id;
        assert_ne!(initial, other);
        let folder = merge(&mut db, "a", "sent", 1, vec![sample(3)], true).unwrap()[0].id;
        assert_ne!(initial, folder);
        let flags = RawMail {
            bytes: vec![],
            read: true,
            ..sample(3)
        };
        let next = merge(&mut db, "a", "INBOX", 1, vec![sample(4), flags], true).unwrap();
        assert_eq!(initial, next[1].id);
        assert!(next[1].read);
        assert_eq!(raw(&db, initial).unwrap(), sample(3).bytes);
        merge(&mut db, "a", "INBOX", 1, vec![], false).unwrap();
        assert_eq!(keys(&db, "a", "INBOX").unwrap().len(), 2);
        merge(&mut db, "a", "INBOX", 2, vec![sample(3)], true).unwrap();
        assert!(raw(&db, initial).is_err());
        assert!(raw(&db, other).is_ok() && raw(&db, folder).is_ok());
        drop(db);
        std::fs::remove_file(file).unwrap();
    }
}
