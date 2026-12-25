//! Regressions for the FTS5 message index: diacritic-insensitive word-prefix search with a
//! substring fallback, trigger sync, backfill on upgrade and the advanced-search operators.

use zalo_rust::store::{fts_match_expression, parse_search_query, MessageStore, StoredMessage};

fn memory_store() -> MessageStore {
    MessageStore::open(":memory:").unwrap()
}

fn msg(id: &str, thread: &str, sender: &str, text: &str, ts: i64, outgoing: bool) -> StoredMessage {
    StoredMessage {
        msg_id: id.into(),
        thread_id: thread.into(),
        sender_id: format!("{sender}_id"),
        sender_name: sender.into(),
        text: text.into(),
        msg_type: "webchat".into(),
        ts,
        is_outgoing: outgoing,
        raw_json: "{}".into(),
    }
}

fn texts(hits: &[StoredMessage]) -> Vec<&str> {
    hits.iter().map(|m| m.text.as_str()).collect()
}

#[test]
fn match_expression_folds_d_and_quotes_prefix_terms() {
    assert_eq!(
        fts_match_expression("Đường  phố!", None).as_deref(),
        Some("\"dường\"* AND \"phố\"*")
    );
    assert_eq!(
        fts_match_expression("hop \"OR\" 1", Some("body")).as_deref(),
        Some("body : (\"hop\"* AND \"OR\"* AND \"1\"*)")
    );
    assert_eq!(fts_match_expression("  ?? -- ", None), None);
}

#[test]
fn fts_index_is_created_backfilled_and_kept_in_sync() {
    let mut store = memory_store();
    assert!(store.has_fts_index());

    store
        .upsert_message(&msg(
            "1001",
            "t1",
            "Lan",
            "Hẹn gặp ở đường Nguyễn Huệ nhé",
            1_000,
            false,
        ))
        .unwrap();
    store
        .upsert_message(&msg(
            "1002",
            "t1",
            "Minh",
            "Báo cáo quý ba đã xong",
            2_000,
            true,
        ))
        .unwrap();
    store
        .upsert_message(&msg("1003", "t2", "Đức", "ok", 3_000, false))
        .unwrap();

    // Diacritic-insensitive, word-prefix and multi-word AND matching.
    assert_eq!(
        texts(&store.search_messages("duong nguyen", 10).unwrap()),
        ["Hẹn gặp ở đường Nguyễn Huệ nhé"]
    );
    assert_eq!(
        texts(&store.search_messages("bao cao", 10).unwrap()),
        ["Báo cáo quý ba đã xong"]
    );
    assert_eq!(
        texts(&store.search_messages("ngu", 10).unwrap()),
        ["Hẹn gặp ở đường Nguyễn Huệ nhé"]
    );
    // Sender names are indexed too (with `đ` folding).
    assert_eq!(texts(&store.search_messages("duc", 10).unwrap()), ["ok"]);

    // Mid-word substrings still match through the LIKE fallback.
    assert_eq!(
        texts(&store.search_messages("áo cá", 10).unwrap()),
        ["Báo cáo quý ba đã xong"]
    );

    // Edits re-index; deletes drop the row.
    store
        .conn
        .execute(
            "UPDATE messages SET text = 'Đã đổi lịch họp' WHERE msg_id = '1002'",
            [],
        )
        .unwrap();
    assert!(store.search_messages("bao cao", 10).unwrap().is_empty());
    assert_eq!(
        texts(&store.search_messages("doi lich", 10).unwrap()),
        ["Đã đổi lịch họp"]
    );
    store
        .conn
        .execute("DELETE FROM messages WHERE msg_id = '1001'", [])
        .unwrap();
    assert!(store.search_messages("nguyen hue", 10).unwrap().is_empty());
    let fts_rows: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM messages_fts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fts_rows, 2);

    store.rebuild_fts().unwrap();
    assert_eq!(
        texts(&store.search_messages("doi lich", 10).unwrap()),
        ["Đã đổi lịch họp"]
    );
}

#[test]
fn fts_backfills_existing_rows_on_upgrade() {
    let store = memory_store();
    store
        .conn
        .execute_batch(
            "DROP TRIGGER messages_fts_ai; DROP TRIGGER messages_fts_ad; DROP TRIGGER messages_fts_au;
             DROP TABLE messages_fts;
             INSERT INTO messages (msg_id, thread_id, sender_name, text, ts, is_outgoing, raw_json)
             VALUES ('7', 't', 'An', 'Tiền điện tháng này', 1, 0, '{}');",
        )
        .unwrap();
    assert!(!store.has_fts_index());
    // Without the index, search keeps working through LIKE.
    assert_eq!(store.search_messages("điện", 5).unwrap().len(), 1);
    drop(store);

    // A store opened on an existing database picks the index up again (file-backed here
    // because `:memory:` cannot be reopened).
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("h.db");
    let db = path.to_str().unwrap();
    {
        let store = MessageStore::open(db).unwrap();
        store
            .conn
            .execute_batch(
                "DROP TRIGGER messages_fts_ai; DROP TRIGGER messages_fts_ad; DROP TRIGGER messages_fts_au;
                 DROP TABLE messages_fts;
                 INSERT INTO messages (msg_id, thread_id, sender_name, text, ts, is_outgoing, raw_json)
                 VALUES ('7', 't', 'An', 'Tiền điện tháng này', 1, 0, '{}');",
            )
            .unwrap();
    }
    let store = MessageStore::open(db).unwrap();
    assert!(store.has_fts_index());
    assert_eq!(
        texts(&store.search_messages("tien dien", 5).unwrap()),
        ["Tiền điện tháng này"]
    );
}

#[test]
fn advanced_search_uses_fts_for_words_and_keeps_operators() {
    let mut store = memory_store();
    store
        .upsert_message(&msg("1", "t1", "Lan", "Gửi hóa đơn tiền nước", 10, false))
        .unwrap();
    store
        .upsert_message(&msg("2", "t2", "Minh", "Hóa đơn điện đã trả", 20, false))
        .unwrap();

    let hits = store
        .search_messages_advanced(&parse_search_query("hoa don"), 10)
        .unwrap();
    assert_eq!(
        texts(&hits),
        ["Hóa đơn điện đã trả", "Gửi hóa đơn tiền nước"]
    );

    let hits = store
        .search_messages_advanced(&parse_search_query("hoa don from:Lan"), 10)
        .unwrap();
    assert_eq!(texts(&hits), ["Gửi hóa đơn tiền nước"]);

    let hits = store
        .search_messages_advanced(&parse_search_query("ước"), 10)
        .unwrap();
    assert_eq!(
        texts(&hits),
        ["Gửi hóa đơn tiền nước"],
        "substring fallback"
    );
}

#[test]
fn advanced_search_keeps_phrases_and_hashtags_with_fts_words() {
    let mut store = memory_store();
    store
        .upsert_message(&msg("1", "t1", "Lan", "Lịch họp #duan sáng mai", 10, false))
        .unwrap();
    store
        .upsert_message(&msg("2", "t1", "Lan", "Lịch họp chiều nay", 20, false))
        .unwrap();
    let hits = store
        .search_messages_advanced(&parse_search_query("lich #duan"), 10)
        .unwrap();
    assert_eq!(texts(&hits), ["Lịch họp #duan sáng mai"]);
    let hits = store
        .search_messages_advanced(&parse_search_query("\"họp chiều\" lich"), 10)
        .unwrap();
    assert_eq!(texts(&hits), ["Lịch họp chiều nay"]);
}

/// Reopening a database whose index is current only checks it: no second backfill, and the
/// row count stays one per message.
#[test]
fn reopening_does_not_duplicate_the_index() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("h.db");
    let db = path.to_str().unwrap();
    {
        let mut store = MessageStore::open(db).unwrap();
        store
            .upsert_message(&msg("1", "t", "An", "xin chào", 1, false))
            .unwrap();
    }
    drop(MessageStore::open(db).unwrap());
    let store = MessageStore::open(db).unwrap();
    let fts_rows: i64 = store
        .conn
        .query_row("SELECT COUNT(*) FROM messages_fts", [], |r| r.get(0))
        .unwrap();
    assert_eq!(fts_rows, 1);
    assert_eq!(
        texts(&store.search_messages("chao", 5).unwrap()),
        ["xin chào"]
    );
}

#[test]
fn v9_backup_preserves_history_and_v10_reopens_with_deletion_markers() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.db");
    let db = path.to_str().unwrap();
    let backup = dir.path().join("history.db.bak-v9");
    {
        let store = MessageStore::open(db).unwrap();
        store.conn.execute_batch(
            "DROP TRIGGER messages_fts_ai; DROP TRIGGER messages_fts_ad; DROP TRIGGER messages_fts_au;
             DROP TABLE messages_fts; DROP TABLE deleted_messages;
             INSERT INTO messages (msg_id, thread_id, sender_name, text, ts, is_outgoing, raw_json)
             VALUES ('7', 't', 'An', 'Tiền điện tháng này', 1, 0, '{}');
             PRAGMA user_version = 9;"
        ).unwrap();
    }
    let version = |conn: &rusqlite::Connection| -> i64 {
        conn.query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap()
    };
    let mut store = MessageStore::open(db).unwrap();
    assert_eq!(version(&store.conn), 10);
    assert!(store.has_fts_index());
    assert_eq!(
        texts(&store.search_messages("tien dien", 5).unwrap()),
        ["Tiền điện tháng này"]
    );
    let snapshot = std::fs::read(&backup).unwrap();
    store.delete_message("t", "7", 1).unwrap();
    drop(store);
    let store = MessageStore::open(db).unwrap();
    assert_eq!(version(&store.conn), 10);
    assert!(store.search_messages("tien dien", 5).unwrap().is_empty());
    assert_eq!(
        store
            .conn
            .query_row(
                "SELECT count(*) FROM deleted_messages WHERE thread_id='t' AND msg_id='7'",
                [],
                |r| r.get::<_, i64>(0)
            )
            .unwrap(),
        1
    );
    assert_eq!(std::fs::read(&backup).unwrap(), snapshot);
    let old =
        rusqlite::Connection::open_with_flags(backup, rusqlite::OpenFlags::SQLITE_OPEN_READ_ONLY)
            .unwrap();
    assert_eq!(version(&old), 9);
    assert_eq!(
        old.query_row("SELECT text FROM messages WHERE msg_id='7'", [], |r| r
            .get::<_, String>(
            0
        ))
        .unwrap(),
        "Tiền điện tháng này"
    );
    assert_eq!(
        old.query_row("PRAGMA integrity_check", [], |r| r.get::<_, String>(0))
            .unwrap(),
        "ok"
    );
}
