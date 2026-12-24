use zalo_rust::windows_toast::*;

#[test]
fn path_to_file_uri_strips_windows_verbatim_prefix() {
    assert_eq!(
        path_to_file_uri(r"\\?\F:\CODE\zalo\avt_123.png"),
        "file:///F:/CODE/zalo/avt_123.png"
    );
    assert_eq!(
        path_to_file_uri(r"C:\Users\My User\icon #1.png"),
        "file:///C:/Users/My%20User/icon%20%231.png"
    );
    assert_eq!(
        path_to_file_uri("file:///C:/already.png"),
        "file:///C:/already.png"
    );
}

#[test]
fn xml_escaping_prevents_markup_injection() {
    let escaped = escape_xml("A & B <script> \"hi\" 'ok'");
    assert_eq!(
        escaped,
        "A &amp; B &lt;script&gt; &quot;hi&quot; &apos;ok&apos;"
    );
}

#[test]
fn toast_xml_includes_quick_reply_when_unmasked_and_omits_when_masked() {
    let open_req = ToastRequest {
        thread_id: "12345".to_string(),
        title: "Hoang".to_string(),
        body: "Xin chào <3".to_string(),
        avatar_path: None,
        masked: false,
        allow_quick_reply: true,
    };
    let xml = build_toast_xml(&open_req);
    assert!(xml.contains("launch=\"open:12345\""));
    assert!(xml.contains("Xin chào &lt;3"));
    assert!(xml.contains("hint-inputId=\"reply\""));
    assert!(xml.contains("arguments=\"reply:12345\""));
    assert!(xml.contains("<audio silent=\"true\"/>"));

    let masked_req = ToastRequest {
        masked: true,
        ..open_req
    };
    let masked_xml = build_toast_xml(&masked_req);
    assert!(!masked_xml.contains("<actions>"));
    assert!(!masked_xml.contains("appLogoOverride"));
}

#[test]
fn parse_activation_routes_quick_reply_and_open_thread() {
    assert_eq!(
        parse_toast_activation("reply:987", Some("  Ok bạn nhé!  ")),
        Some(ToastAction::QuickReply {
            thread_id: "987".to_string(),
            text: "Ok bạn nhé!".to_string(),
        })
    );
    assert_eq!(
        parse_toast_activation("reply:987", Some("   ")),
        Some(ToastAction::OpenThread {
            thread_id: "987".to_string(),
        })
    );
    assert_eq!(
        parse_toast_activation("open:987", None),
        Some(ToastAction::OpenThread {
            thread_id: "987".to_string(),
        })
    );
    assert_eq!(parse_toast_activation("", None), None);
}

#[test]
fn an_old_toast_cannot_reply_as_a_new_account() {
    let action = ToastAction::QuickReply {
        thread_id: "thread-1".into(),
        text: "Xin chào".into(),
    };
    push_toast_action(4, action.clone());
    assert!(take_pending_actions(5).is_empty());
    push_toast_action(5, action.clone());
    assert_eq!(take_pending_actions(5), vec![action]);
    assert!(take_pending_actions(5).is_empty());
}
