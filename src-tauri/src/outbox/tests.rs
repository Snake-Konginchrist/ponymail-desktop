use super::*;
use smtp::Failure;

fn queue() -> Connection {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        "CREATE TABLE outbox(id TEXT PRIMARY KEY,content TEXT,due INTEGER,status TEXT);
         INSERT INTO outbox VALUES ('due','',0,'pending');",
    )
    .unwrap();
    db
}

#[test]
fn temporary_retries_are_bounded_and_exclusive() {
    let mut db = queue();
    let mut time = 0;
    for delay in [1, 5, 15, 0] {
        assert!(claim(&mut db, time - 1).unwrap().is_none());
        let (id, _, previous) = claim(&mut db, time).unwrap().unwrap();
        assert!(claim(&mut db, time).unwrap().is_none());
        finish(
            &db,
            &id,
            &previous,
            Err(Failure::Temporary(String::new())),
            time,
        )
        .unwrap();
        time += delay * 60_000;
    }
    assert!(claim(&mut db, i64::MAX).unwrap().is_none());
    assert_eq!(
        db.query_row("SELECT status FROM outbox", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "exhausted"
    );
}

#[test]
fn terminal_or_interrupted_delivery_never_requeues() {
    for result in [
        None,
        Some(Ok(())),
        Some(Err(Failure::Uncertain)),
        Some(Err(Failure::Local(String::new()))),
        Some(Err(Failure::Rejected(String::new()))),
    ] {
        let mut db = queue();
        let (id, _, previous) = claim(&mut db, 0).unwrap().unwrap();
        if let Some(result) = result {
            finish(&db, &id, &previous, result, 0).unwrap();
        }
        recover(&db).unwrap();
        assert!(claim(&mut db, i64::MAX).unwrap().is_none());
    }
}

#[test]
fn completed_send_preserves_newer_draft_for_same_account() {
    let db = Connection::open_in_memory().unwrap();
    db.execute_batch(
        r#"CREATE TABLE draft(id INTEGER PRIMARY KEY,account TEXT,content TEXT);
        INSERT INTO draft VALUES(1,'a','{"revision":"old"}');
        REPLACE INTO draft VALUES(1,'a','{"revision":"new"}');"#,
    )
    .unwrap();
    assert_eq!(clear(&db, "a", "old").unwrap(), 0);
    assert_eq!(clear(&db, "a", "new").unwrap(), 1);
}
