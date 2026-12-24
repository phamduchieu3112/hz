//! Draft reply restore after the in-memory thread window drops older messages.

use zalo_rust::chat::ChatMessage;
use zalo_rust::gui::{
    apply_draft_reply_edit, draft_reply_from_window, draft_reply_matches_edit,
    draft_reply_matches_id, draft_reply_unavailable, draft_still_matches_sent,
};
use zalo_rust::store::MessageStore;

fn msg(id: &str) -> ChatMessage {
    ChatMessage {
        id: id.into(),
        text: id.into(),
        ..Default::default()
    }
}

#[test]
fn draft_reply_survives_when_compaction_drops_the_quoted_message() {
    let kept = vec![msg("recent")];
    let saved = msg("old-quote");
    let restored = draft_reply_from_window(&kept, "old-quote", Some(&saved))
        .expect("saved quote restores the reply");
    assert_eq!(restored.id, "old-quote");
}

#[test]
fn draft_reply_prefers_the_live_message_over_the_saved_quote() {
    let live = msg("old-quote");
    let mut saved = msg("old-quote");
    saved.text = "stale".into();
    let restored =
        draft_reply_from_window(&[live], "old-quote", Some(&saved)).expect("live message wins");
    assert_eq!(restored.text, "old-quote");
}

#[test]
fn draft_reply_stays_missing_when_neither_window_nor_saved_quote_matches() {
    let saved = msg("other");
    assert!(draft_reply_from_window(&[msg("recent")], "gone", Some(&saved)).is_none());
}

#[test]
fn draft_reply_match_follows_storage_id_and_edit_identity() {
    let mut quoted = msg("server-id");
    quoted.backup_local_id = Some("local-id".into());
    quoted.ts = 40;
    assert!(draft_reply_matches_id(&quoted, "local-id", 0));
    assert!(draft_reply_matches_id(&quoted, "", 40));
    assert!(!draft_reply_matches_id(&quoted, "other", 40));
    assert!(draft_reply_matches_edit(&quoted, "server-id", 99));
    assert!(!draft_reply_matches_edit(&quoted, "local-id", 40));
}

#[test]
fn draft_reply_edit_rewrites_the_saved_quote() {
    let mut quoted = msg("old-id");
    apply_draft_reply_edit(&mut quoted, "new text", "new-id", 77);
    assert_eq!(quoted.text, "new text");
    assert_eq!(quoted.id, "new-id");
    assert_eq!(quoted.ts, 77);
    assert!(quoted.edited);
}

#[test]
fn draft_reply_unavailable_covers_vanish_and_recall_text() {
    let mut quoted = msg("quote");
    assert!(!draft_reply_unavailable(&quoted));
    quoted.text = "[Tin nhắn đã biến mất]".into();
    assert!(draft_reply_unavailable(&quoted));
    quoted.text = "[Đã thu hồi] secret".into();
    assert!(draft_reply_unavailable(&quoted));
    quoted.text = "[Tin nhắn đã thu hồi]".into();
    assert!(draft_reply_unavailable(&quoted));
}

#[test]
fn clearing_a_quote_only_reply_ref_drops_the_draft_row() {
    let mut store = MessageStore::open(":memory:").expect("open in-memory store");
    store
        .set_draft("thread", "", "quote-id", 1)
        .expect("save quote-only draft");
    assert_eq!(store.list_draft_threads(), vec!["thread".to_string()]);
    store
        .set_draft("thread", "", "", 2)
        .expect("clear quote-only draft");
    assert!(store.get_draft("thread").is_none());
    assert!(store.list_draft_threads().is_empty());
}

#[test]
fn clearing_a_reply_ref_keeps_draft_text() {
    let mut store = MessageStore::open(":memory:").expect("open in-memory store");
    store
        .set_draft("thread", "hello", "old-id", 1)
        .expect("save text draft");
    store
        .set_draft("thread", "hello", "", 2)
        .expect("clear reply ref");
    let draft = store.get_draft("thread").expect("text draft remains");
    assert_eq!(draft.text, "hello");
    assert!(draft.reply_ref.is_empty());
    assert_eq!(store.list_draft_threads(), vec!["thread".to_string()]);
}

#[test]
fn sent_quote_does_not_clear_a_newer_reply_only_draft() {
    assert!(!draft_still_matches_sent(
        None,
        Some("quote-id"),
        "sent text",
        Some("quote-id"),
    ));
    assert!(!draft_still_matches_sent(
        Some("sent text"),
        None,
        "sent text",
        Some("quote-id"),
    ));
    assert!(draft_still_matches_sent(
        Some("sent text"),
        Some("quote-id"),
        "sent text",
        Some("quote-id"),
    ));
}

#[test]
fn sent_plain_message_does_not_clear_a_newer_reply_draft() {
    assert!(!draft_still_matches_sent(None, Some("quote-id"), "", None));
    assert!(draft_still_matches_sent(None, None, "", None));
    assert!(!draft_still_matches_sent(Some("new"), None, "old", None));
}
