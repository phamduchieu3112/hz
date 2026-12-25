use super::*;

#[test]
fn oneone_pin_body_uses_nested_topic_and_conversation_id() {
    let msg = ChatMessage {
        id: "9001".to_string(),
        client_message_id: "1700001".to_string(),
        sender: "Bạn".to_string(),
        text: "Ghim tin 1-1".to_string(),
        is_outgoing: true,
        kind: crate::message_model::MessageKind::Text,
        ..Default::default()
    };
    let params = message_topic_params(&msg, "u123456", "999888", "Alice");
    assert_eq!(params["global_msg_id"], "9001");
    assert_eq!(params["client_msg_id"], "1700001");
    assert_eq!(params["senderUid"], "999888");
    assert_eq!(params["senderName"], "Alice");
    assert_eq!(params["title"], "Ghim tin 1-1");
    assert_eq!(params["msg_type"], 1);

    let body = oneone_pin_topic_body(&board_grid("u123456", false), params.to_string(), 7);
    assert_eq!(body["conversationId"], "123456");
    assert_eq!(body["version"], 7);
    assert_eq!(body["lang"], "vi");
    assert!(body.get("uid").is_none());
    assert!(body.get("needPin").is_none());
    assert_eq!(body["topic"]["type"], MSG_TOPIC);
    assert_eq!(body["topic"]["pinAct"], 1);
    assert_eq!(body["topic"]["src"], -1);
}

#[test]
fn group_pin_body_omits_need_pin_and_src() {
    let msg = ChatMessage {
        id: "9002".to_string(),
        client_message_id: "1700002".to_string(),
        sender: "Bob".to_string(),
        text: "".to_string(),
        is_outgoing: false,
        kind: crate::message_model::MessageKind::Photo,
        ..Default::default()
    };
    let params = message_topic_params(&msg, "g555000", "999888", "Alice");
    assert_eq!(params["msg_type"], 32);
    assert_eq!(params["title"], "[Hình ảnh]");
    assert_eq!(params["senderName"], "Bob");

    let body = group_pin_topic_body(&board_grid("g555000", true), params.to_string(), "imei-1");
    assert_eq!(body["grid"], "555000");
    assert_eq!(body["type"], MSG_TOPIC);
    assert_eq!(body["pinAct"], 1);
    assert_eq!(body["imei"], "imei-1");
    assert!(body.get("needPin").is_none());
    assert!(body.get("src").is_none());
}

#[test]
fn unpin_body_matches_oneone_and_group_schemas() {
    let g = unpin_topic_body("555000", true, "t-group-1", 4);
    assert_eq!(g["grid"], "555000");
    assert_eq!(g["boardVersion"], 4);
    assert_eq!(g["topics"][0]["topicId"], "t-group-1");
    assert_eq!(g["topics"][0]["topicType"], MSG_TOPIC);

    let f = unpin_topic_body("123456", false, "t-11-1", 9);
    assert_eq!(f["conversationId"], "123456");
    assert_eq!(f["version"], 9);
    assert_eq!(f["lang"], "vi");
    assert!(f.get("uid").is_none());
    assert_eq!(f["topics"][0]["topicId"], "t-11-1");
    assert_eq!(f["topics"][0]["topicType"], MSG_TOPIC);
}

#[test]
fn parse_board_topics_extracts_version_sender_and_preview() {
    let resp = json!({
        "error_code": 0,
        "data": {
            "version": 12,
            "data": [
                {
                    "id": "topic-abc",
                    "params": "{\"global_msg_id\":\"8881\",\"client_msg_id\":\"1701\",\"senderName\":\"Alice\",\"title\":\"Hello pinned\"}"
                }
            ]
        }
    });
    let (topics, ver) = parse_board_topics_with_version(&resp);
    assert_eq!(ver, 12);
    assert_eq!(topics.len(), 1);
    assert_eq!(topics[0].id, "topic-abc");
    assert_eq!(topics[0].msg_ids, vec!["8881", "1701"]);
    assert_eq!(topics[0].sender, "Alice");
    assert_eq!(topics[0].preview, "Hello pinned");

    let created = json!({ "error_code": 0, "data": { "topic": { "id": "topic-xyz" } } });
    assert_eq!(extract_created_topic_id(&created), "topic-xyz");
}
