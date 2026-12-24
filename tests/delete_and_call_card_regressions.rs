use zalo_rust::chat::{is_hidden_deleted_or_empty_message, merge_thread_into, ChatMessage, Thread};
use zalo_rust::message_model::MessageKind;
use zalo_rust::sync_proto::format_sync_v2_call_text;

#[test]
fn issue_353_deleted_and_blank_stubs_are_hidden_and_skipped_on_merge() {
    assert_eq!(
        MessageKind::from_wire_name("chat.delete"),
        MessageKind::Delete
    );
    assert_eq!(
        MessageKind::from_wire_name("chat.deleted"),
        MessageKind::Delete
    );
    assert_eq!(MessageKind::from_wire_name("-27"), MessageKind::Delete);

    let deleted_msg = ChatMessage {
        kind: MessageKind::Delete,
        id: "9001".into(),
        text: "stale text".into(),
        ts: 1_700_000_000_000,
        ..Default::default()
    };
    assert!(is_hidden_deleted_or_empty_message(&deleted_msg));

    let blank_stub = ChatMessage {
        id: "9002".into(),
        text: "   ".into(),
        ts: 1_700_000_001_000,
        ..Default::default()
    };
    assert!(is_hidden_deleted_or_empty_message(&blank_stub));

    let normal_msg = ChatMessage {
        id: "9003".into(),
        text: "Xin chào".into(),
        ts: 1_700_000_002_000,
        ..Default::default()
    };
    assert!(!is_hidden_deleted_or_empty_message(&normal_msg));

    let sticker_msg = ChatMessage {
        id: "9004".into(),
        sticker_id: Some(12345),
        ts: 1_700_000_003_000,
        ..Default::default()
    };
    assert!(!is_hidden_deleted_or_empty_message(&sticker_msg));

    let mut target = Thread {
        id: "user_1".into(),
        name: "Test".into(),
        messages: vec![normal_msg],
        ..Default::default()
    };
    let incoming = Thread {
        id: "user_1".into(),
        name: "Test".into(),
        messages: vec![deleted_msg, blank_stub, sticker_msg],
        ..Default::default()
    };
    merge_thread_into(&mut target, incoming, false);
    assert_eq!(target.messages.len(), 2);
    assert_eq!(target.messages[0].id, "9003");
    assert_eq!(target.messages[1].id, "9004");
}

#[test]
fn issue_355_calltime_not_missed_and_server_call_replaces_local_synthetic_card() {
    let (txt_no_dur, is_vid, dur) = format_sync_v2_call_text(
        "",
        Some("recommened.calltime"),
        None,
        Some("Cuộc gọi"),
        false,
    );
    assert!(!is_vid);
    assert_eq!(dur, None);
    assert!(
        !txt_no_dur.contains("nhỡ") && !txt_no_dur.contains("(0s)"),
        "recommened.calltime must not be mislabeled as missed: {txt_no_dur}"
    );

    let (txt_calltime_key, _, dur2) = format_sync_v2_call_text(
        "",
        Some("recommened.calltime"),
        Some(r#"{"callTime": 42}"#),
        Some("Cuộc gọi"),
        false,
    );
    assert_eq!(dur2, Some(42));
    assert!(
        txt_calltime_key.contains("(42s)"),
        "got: {txt_calltime_key}"
    );

    let (txt_missed, _, _) = format_sync_v2_call_text(
        "",
        Some("recommened.misscall"),
        None,
        Some("Cuộc gọi"),
        false,
    );
    assert!(txt_missed.contains("nhỡ"), "got: {txt_missed}");

    let local_card = ChatMessage {
        id: "call_1700000100".into(),
        text: "📞 Cuộc gọi đến (42s)".into(),
        is_outgoing: true,
        ts: 1_700_000_100,
        ..Default::default()
    };
    let server_card = ChatMessage {
        id: "777888999".into(),
        text: "📞 Cuộc gọi thoại đến (42s)".into(),
        is_outgoing: false,
        ts: 1_700_000_105_000,
        ..Default::default()
    };

    let mut target = Thread {
        id: "user_2".into(),
        name: "Caller".into(),
        messages: vec![local_card],
        ..Default::default()
    };
    let incoming = Thread {
        id: "user_2".into(),
        name: "Caller".into(),
        messages: vec![server_card],
        ..Default::default()
    };
    merge_thread_into(&mut target, incoming, false);
    assert_eq!(
        target.messages.len(),
        1,
        "local synthetic call card must be replaced by server card"
    );
    assert_eq!(target.messages[0].id, "777888999");
}
