use super::*;

#[test]
fn encodes_text_effect_into_zalo_native_text_properties() {
    let fx = TextEffect {
        size: "giant".to_string(),
        color: "f7b503".to_string(),
        font: String::new(),
        italic: true,
        bold: false,
        underline: true,
        strike: false,
        spans: Vec::new(),
        typo_id: None,
        raw_property_ext: None,
    };
    let (clean, props) = extract_zalo_rtf_text_properties_with_effect("Hi", Some(&fx));
    assert_eq!(clean, "Hi");
    let parsed: Value = serde_json::from_str(&props.expect("textProperties")).expect("json");
    assert_eq!(parsed["ver"], 0);
    assert_eq!(parsed["styles"][0]["start"], 0);
    assert_eq!(parsed["styles"][0]["len"], 2);
    assert_eq!(parsed["styles"][0]["st"], "f_20,c_f7b503,i,u");
}

#[test]
fn decodes_incoming_rtf_and_property_ext_text_effects() {
    let rtf_item = json!({
        "msgId": "501",
        "msgType": "webchat",
        "uidFrom": "123",
        "content": {
            "action": "rtf",
            "title": "Mini",
            "params": "{\"styles\":[{\"start\":0,\"len\":4,\"st\":\"f_13,c_15a85f\"}],\"ver\":0}"
        }
    });
    let parsed_rtf = parse_chat_message(&rtf_item).expect("rtf msg");
    let fx = parsed_rtf.text_effect.expect("text_effect");
    assert_eq!(fx.size, "small");
    assert_eq!(fx.color, "15a85f");
    assert!(!parsed_rtf.text.starts_with("**"));

    let prop_item = json!({
        "msgId": "502",
        "msgType": "chat.text",
        "uidFrom": "123",
        "content": "Text",
        "propertyExt": {
            "size": 256,
            "color": 0x00f7_b503_i64,
            "ext": "{\"fontStyle\":\"Young\"}"
        }
    });
    let parsed_prop = parse_chat_message(&prop_item).expect("prop msg");
    let fx2 = parsed_prop.text_effect.expect("prop text_effect");
    assert_eq!(fx2.size, "giant");
    assert_eq!(fx2.color, "f7b503");
    assert_eq!(fx2.font, "young");
    assert!(fx2.italic);
    assert!(fx2.raw_property_ext.is_some());

    let mini_item = json!({
        "msgId": "503",
        "msgType": "chat.text",
        "uidFrom": "123",
        "content": "Mini",
        "propertyExt": { "size": 50, "color": -1, "type": -1 }
    });
    let parsed_mini = parse_chat_message(&mini_item).expect("mini msg");
    assert_eq!(parsed_mini.text_effect.expect("mini fx").size, "small");

    let unset_item = json!({
        "msgId": "504",
        "msgType": "chat.text",
        "uidFrom": "123",
        "content": "Normal",
        "propertyExt": { "size": -1, "color": -1, "type": -1 }
    });
    let parsed_unset = parse_chat_message(&unset_item).expect("unset msg");
    assert!(parsed_unset.text_effect.is_none());

    let decor_young = json!({
        "msgId": "505",
        "msgType": "webchat",
        "uidFrom": "123",
        "content": "Yuu",
        "propertyExt": {
            "size": -1,
            "color": -1,
            "type": -1,
            "subType": 0,
            "ext": "{\"decorInfo\":{\"decorType\":4,\"typoId\":15433}}"
        }
    });
    let parsed_young = parse_chat_message(&decor_young).expect("young decor");
    let fx_y = parsed_young.text_effect.expect("young fx");
    assert_eq!(fx_y.typo_id, Some(15433));
    assert_eq!(fx_y.font, "young");
    assert_eq!(fx_y.color, "f7b503");
    assert!(fx_y.italic);

    let decor_pixel = json!({
        "msgId": "506",
        "msgType": "webchat",
        "uidFrom": "123",
        "content": "Hhy",
        "propertyExt": {
            "size": -1,
            "color": -1,
            "type": -1,
            "subType": 0,
            "ext": "{\"decorInfo\":{\"decorType\":4,\"typoId\":13598}}"
        }
    });
    let parsed_pixel = parse_chat_message(&decor_pixel).expect("pixel decor");
    let fx_p = parsed_pixel.text_effect.expect("pixel fx");
    assert_eq!(fx_p.typo_id, Some(13598));
    assert_eq!(fx_p.font, "pixel");
}

#[test]
fn rtf_per_selection_spans_split_edit_and_encode_utf16() {
    let mut fx = TextEffect::default();
    fx.apply_style_range(1, 4, |s| s.bold = true);
    let (clean, props) = extract_zalo_rtf_text_properties_with_effect("Chào", Some(&fx));
    assert_eq!(clean, "Chào");
    let parsed: Value = serde_json::from_str(&props.expect("rtf props")).expect("json");
    assert_eq!(parsed["styles"], json!([{"start": 1, "len": 3, "st": "b"}]));

    fx.apply_style_range(0, 2, |s| s.italic = true);
    assert_eq!(fx.spans.len(), 3);
    assert_eq!(
        (
            fx.spans[0].start,
            fx.spans[0].end,
            fx.spans[0].italic,
            fx.spans[0].bold
        ),
        (0, 1, true, false)
    );
    assert_eq!(
        (
            fx.spans[1].start,
            fx.spans[1].end,
            fx.spans[1].italic,
            fx.spans[1].bold
        ),
        (1, 2, true, true)
    );
    assert_eq!(
        (
            fx.spans[2].start,
            fx.spans[2].end,
            fx.spans[2].italic,
            fx.spans[2].bold
        ),
        (2, 4, false, true)
    );

    assert!(fx.selection_style_flags(1, 4).bold);
    assert!(!fx.selection_style_flags(1, 4).italic);

    fx.adjust_spans_for_text_edit("Chào", "Chào bạn");
    assert_eq!(fx.spans[2].end, 4);
}

#[test]
fn astral_characters_count_as_two_utf16_units_on_the_wire() {
    let mut fx = TextEffect::default();
    fx.apply_style_range(1, 3, |span| span.bold = true);
    let (_, props) = extract_zalo_rtf_text_properties_with_effect("🙂a🌿b", Some(&fx));
    let parsed: Value = serde_json::from_str(&props.unwrap()).unwrap();
    assert_eq!(parsed["styles"], json!([{"start": 2, "len": 3, "st": "b"}]));
}
