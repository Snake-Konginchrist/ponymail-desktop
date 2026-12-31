use super::*;
use crate::smtp::Failure;

// 保存和投递的正文可能因签名、地址规整而不同，不能用投递正文比较草稿。
#[derive(serde::Deserialize, Serialize)]
pub struct Snapshot {
    #[serde(flatten)]
    pub draft: Draft,
    pub revision: String,
}

pub fn clear(db: &Connection, account: &str, revision: &str) -> rusqlite::Result<usize> {
    db.execute(
        "DELETE FROM draft WHERE id=1 AND account=? AND json_extract(content,'$.revision')=?",
        params![account, revision],
    )
}

pub fn recover(db: &Connection) -> Reply<()> {
    // 崩溃时可能已受理但未落库，绝不能重新加入待发队列。
    db.execute(
        "UPDATE outbox SET status='uncertain' WHERE status='sending'",
        [],
    )
    .map_err(db_error)?;
    Ok(())
}

pub fn claim(db: &mut Connection, time: i64) -> Reply<Option<(String, String, String)>> {
    // 在同一写事务中读取重试轮次并抢占，提交后才进行网络操作。
    let tx = db
        .transaction_with_behavior(rusqlite::TransactionBehavior::Immediate)
        .map_err(db_error)?;
    let task: Option<(String, String, String)> = tx
        .query_row(
            "SELECT id,content,status FROM outbox WHERE due<=?
         AND status IN ('pending','retry1','retry2','retry3') ORDER BY due LIMIT 1",
            [time],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()
        .map_err(db_error)?;
    if let Some((id, _, _)) = &task {
        tx.execute("UPDATE outbox SET status='sending' WHERE id=?", [id])
            .map_err(db_error)?;
    }
    tx.commit().map_err(db_error)?;
    Ok(task)
}

pub fn finish(
    db: &Connection,
    id: &str,
    previous: &str,
    result: Result<(), Failure>,
    time: i64,
) -> Reply<()> {
    let (status, minutes) = match result {
        Ok(()) => {
            db.execute("DELETE FROM outbox WHERE id=? AND status='sending'", [id])
                .map_err(db_error)?;
            return Ok(());
        }
        Err(Failure::Uncertain) => ("uncertain", 0),
        Err(Failure::Rejected(_)) => ("rejected", 0),
        Err(Failure::Local(_)) => ("failed", 0),
        Err(Failure::Temporary(_)) => match previous {
            "pending" => ("retry1", 1),
            "retry1" => ("retry2", 5),
            "retry2" => ("retry3", 15),
            _ => ("exhausted", 0),
        },
    };
    db.execute(
        "UPDATE outbox SET status=?,due=COALESCE(?,due) WHERE id=? AND status='sending'",
        params![status, (minutes > 0).then_some(time + minutes * 60_000), id],
    )
    .map_err(db_error)?;
    Ok(())
}
