//! Regression tests for T6 (A10): session secrets must not reach traces, error
//! strings, close reasons or the request logger. Fully offline: no socket is opened.

use serde_json::json;
use zalo_rust::session::url_host_and_path;
use zalo_rust::socket::{
    redacted_auth_rejection, redacted_envelope_summary, redacted_header_names,
};
use zalo_rust::tg_bridge::{bridge_http_error, TgClient};

#[test]
fn envelope_summary_keeps_only_shape() {
    let envelope = json!({
        "cmd": 501,
        "sub_cmd": 0,
        "encrypt": 2,
        "error_code": 0,
        "zpw_sek": "SECRET123",
        "cookie": "zpsid=ABC",
        "data": "c2VjcmV0LXBheWxvYWQ=",
        "key": "S0VZS0VZ"
    });
    let out = redacted_envelope_summary(&envelope);
    for leaked in [
        "SECRET123",
        "ABC",
        "zpw_sek",
        "cookie",
        "c2VjcmV0LXBheWxvYWQ",
        "S0VZS0VZ",
    ] {
        assert!(!out.contains(leaked), "summary leaked {leaked:?}: {out}");
    }
    assert!(out.contains("cmd=501"), "{out}");
    assert!(out.contains("encrypt=2"), "{out}");
    assert!(out.contains("error_code=0"), "{out}");
    assert!(out.contains("bytes"), "{out}");
}

#[test]
fn envelope_summary_never_echoes_string_values_of_known_fields() {
    let envelope = json!({ "cmd": "zpw_enk=TOPSECRET", "error_code": "cookie=XYZ" });
    let out = redacted_envelope_summary(&envelope);
    assert!(!out.contains("TOPSECRET"), "{out}");
    assert!(!out.contains("XYZ"), "{out}");
}

#[test]
fn header_names_only() {
    let out =
        redacted_header_names(["set-cookie".to_string(), "x-zpw-sek".to_string()].into_iter());
    assert!(out.contains("set-cookie"));
    assert!(out.contains("x-zpw-sek"));
    assert!(!out.contains(':'), "header values must not appear: {out}");
}

#[test]
fn auth_rejection_keeps_code_and_length_only() {
    let body = r#"{"error_code":-102,"error_message":"bad","data":{"zpw_enk":"FAKE_SECRET_999"}}"#;
    let out = redacted_auth_rejection(body);
    assert!(!out.contains("FAKE_SECRET_999"), "{out}");
    assert!(!out.contains("zpw_enk"), "{out}");
    assert!(out.contains("-102"), "{out}");
    assert!(out.contains(&body.len().to_string()), "{out}");

    let garbage = "not json at all FAKE_SECRET_999";
    let out = redacted_auth_rejection(garbage);
    assert!(!out.contains("FAKE_SECRET_999"), "{out}");
}

#[test]
fn tg_client_debug_hides_token() {
    let client = match TgClient::new("123:ABC") {
        Ok(c) => c,
        Err(e) => panic!("TgClient::new failed: {e}"),
    };
    let dbg = format!("{client:?}");
    assert!(!dbg.contains("123:ABC"), "{dbg}");
    assert!(dbg.contains("<redacted>"), "{dbg}");
}

#[test]
fn bridge_errors_drop_the_token_url() {
    let err = match reqwest::Client::new().get("not a valid url").build() {
        Err(e) => e,
        Ok(_) => panic!("malformed URL unexpectedly built"),
    };
    let token_url = match reqwest::Url::parse("https://api.telegram.org/bot123:ABC/getUpdates") {
        Ok(u) => u,
        Err(e) => panic!("fixture URL: {e}"),
    };
    let err = err.with_url(token_url);
    assert!(
        err.to_string().contains("/bot123:ABC/"),
        "fixture must carry the URL first"
    );
    let out = format!("{:#}", bridge_http_error(err));
    assert!(!out.contains("/bot123:ABC/"), "{out}");
    assert!(!out.contains("123:ABC"), "{out}");
}

#[test]
fn url_host_and_path_drops_query_and_userinfo() {
    let url = "https://user:pw@tt-chat2-wpa.chat.zalo.me/api/message/sms?zpw_ver=693&params=ENCRYPTED&zpw_sek=S";
    let out = url_host_and_path(url);
    assert_eq!(out, "tt-chat2-wpa.chat.zalo.me/api/message/sms");
    assert_eq!(
        url_host_and_path("wss://ws1-msg.chat.zalo.me/?t=1"),
        "ws1-msg.chat.zalo.me/"
    );
    assert_eq!(url_host_and_path("not a url ?secret=1"), "<invalid url>");
}

#[test]
fn socket_source_no_longer_formats_payloads_into_errors() {
    let src = include_str!("../src/socket.rs");
    assert!(!src.contains("auth rejected: {text}"));
    assert!(!src.contains("truncate(&envelope.to_string()"));
    assert!(!src.contains("\"auth body {}\", truncate"));
    assert!(!src.contains("close {c:?}"));
    assert!(!src.contains("v.to_str().unwrap_or(\"<bin>\")"));
}

#[test]
fn session_source_logs_without_query_or_bodies() {
    let src = include_str!("../src/session.rs");
    assert!(!src.contains("HTTP {status} from {url}: {}"));
    assert!(!src.contains(".at(url)"));
}
