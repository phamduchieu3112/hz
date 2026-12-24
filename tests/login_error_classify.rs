//! Password-login failures become a fixed Vietnamese message by kind; the
//! technical detail is redacted and bounded, and only goes to the log and the copy button.

use anyhow::anyhow;
use serde_json::json;
use zalo_rust::login_error::{LoginFailure, LoginFailureKind, DETAIL_MAX_CHARS};
use zalo_rust::session::{Session, SessionError};

/// Source text with Windows line endings normalised, so the anchors match on every checkout.
fn src(path: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(path))
        .expect("source")
        .replace("\r\n", "\n")
}

#[test]
fn server_codes_map_to_kinds_and_unknown_codes_keep_their_number() {
    for (code, kind) in [
        (18060, LoginFailureKind::ProtocolOutdated),
        (18022, LoginFailureKind::ProtocolOutdated),
        (18012, LoginFailureKind::Rejected { code: 18012 }),
        (429, LoginFailureKind::Rejected { code: 429 }),
        (600, LoginFailureKind::Rejected { code: 600 }),
        (-102, LoginFailureKind::Rejected { code: -102 }),
        (114, LoginFailureKind::Rejected { code: 114 }),
        (99999, LoginFailureKind::Rejected { code: 99999 }),
    ] {
        let err = anyhow::Error::new(
            SessionError::new(code, "msg").at("id.zalo.me/api/login/loginByPasswv2"),
        );
        assert_eq!(LoginFailure::classify(&err).kind, kind, "{code}");
        let wrapped = err.context("đăng nhập");
        assert_eq!(
            LoginFailure::classify(&wrapped).kind,
            kind,
            "{code} under a context layer"
        );
    }
    assert!(LoginFailureKind::Rejected { code: 18012 }
        .title()
        .contains("18012"));
}

#[test]
fn the_code_hidden_in_the_decrypted_envelope_is_a_session_error() {
    let err = Session::check_api_error(
        json!({ "error_code": 18022, "error_message": "Invalid Signature" }),
    )
    .unwrap_err();
    assert_eq!(
        LoginFailure::classify(&err).kind,
        LoginFailureKind::ProtocolOutdated
    );
    let src = src("src/login.rs");
    let pw = src
        .split_once("pub async fn login_by_password(")
        .expect("v2 login")
        .1;
    let pw = pw.split_once("\n}\n").expect("end").0;
    assert!(
        pw.contains("Session::check_api_error("),
        "inner error code is typed"
    );
    assert!(
        !pw.contains("bail!(\"login error"),
        "no untyped inner error"
    );
}

#[test]
fn http_status_lines_and_other_errors() {
    let classify = |e: anyhow::Error| LoginFailure::classify(&e).kind;
    assert_eq!(
        classify(anyhow!("HTTP 503 Service Unavailable from h/p (10 bytes)")),
        LoginFailureKind::ServerUnavailable
    );
    assert_eq!(
        classify(anyhow!("HTTP 500 Internal Server Error from h/p (0 bytes)")),
        LoginFailureKind::ServerUnavailable
    );
    assert_eq!(
        classify(anyhow!("HTTP 429 Too Many Requests from h/p (0 bytes)")),
        LoginFailureKind::RateLimited
    );
    assert_eq!(
        classify(anyhow!("HTTP 404 Not Found from h/p (0 bytes)")),
        LoginFailureKind::Unknown
    );
    assert_eq!(
        classify(anyhow!("AES-256 padding failed")),
        LoginFailureKind::Unknown
    );
}

#[test]
fn only_connect_timeout_and_request_errors_count_as_network() {
    assert_eq!(
        LoginFailureKind::from_parts(None, true, "error sending request"),
        LoginFailureKind::Network
    );
    assert_eq!(
        LoginFailureKind::from_parts(None, false, "error decoding response body"),
        LoginFailureKind::Unknown
    );
    assert_eq!(
        LoginFailureKind::from_parts(Some(18060), true, "x"),
        LoginFailureKind::ProtocolOutdated
    );
    // A real reqwest error built offline (an invalid URL) is a builder error, not a network one,
    // and its cause still reaches the detail through the chain.
    let builder = reqwest::Client::new()
        .get("http://[::1")
        .build()
        .unwrap_err();
    let err = anyhow::Error::new(builder).context("gửi yêu cầu đăng nhập");
    let failure = LoginFailure::classify(&err);
    assert_eq!(failure.kind, LoginFailureKind::Unknown);
    assert!(
        failure.detail.contains("gửi yêu cầu đăng nhập: "),
        "{}",
        failure.detail
    );
    assert!(
        failure.detail.len() > "gửi yêu cầu đăng nhập: ".len(),
        "{}",
        failure.detail
    );
}

#[test]
fn detail_is_redacted_and_bounded_by_characters() {
    let err = anyhow!("failed https://id.zalo.me/api/login?zpw_sek=AAA&imei=BBB&password=CCC end");
    let detail = LoginFailure::classify(&err).detail;
    for secret in ["AAA", "BBB", "CCC"] {
        assert!(!detail.contains(secret), "{detail}");
    }
    let long = anyhow!("{}", "ệ".repeat(5_000));
    let detail = LoginFailure::classify(&long).detail;
    assert!(
        detail.chars().count() <= DETAIL_MAX_CHARS,
        "{}",
        detail.chars().count()
    );
}

#[test]
fn every_kind_has_a_fixed_vietnamese_message() {
    let kinds = [
        LoginFailureKind::Network,
        LoginFailureKind::ServerUnavailable,
        LoginFailureKind::RateLimited,
        LoginFailureKind::ProtocolOutdated,
        LoginFailureKind::AccountInfoMissing,
        LoginFailureKind::Rejected { code: 123 },
        LoginFailureKind::Unknown,
    ];
    for kind in kinds {
        let (title, hint) = (kind.title(), kind.hint());
        assert!(!title.is_empty() && !hint.is_empty(), "{kind:?}");
        for text in [title.as_str(), hint] {
            let lower = text.to_lowercase();
            for english in ["error", "failed", "server", "http", "login", "{"] {
                assert!(!lower.contains(english), "{kind:?}: {text}");
            }
        }
        let shown = LoginFailure {
            kind,
            detail: "error sending request".into(),
        }
        .message();
        assert!(shown.starts_with(&title) && shown.contains(hint), "{shown}");
        assert!(
            !shown.contains("error sending request"),
            "detail is never shown: {shown}"
        );
    }
    let missing = LoginFailure::account_info_missing();
    assert_eq!(missing.kind, LoginFailureKind::AccountInfoMissing);
    assert!(missing
        .message()
        .contains("Không lấy được thông tin tài khoản"));
    assert!(missing.detail.is_empty());
}

#[test]
fn the_gui_shows_the_kind_message_and_copies_the_detail() {
    let gui = src("src/gui.rs");
    assert!(
        !gui.contains("format!(\"Lỗi đăng nhập: {err}\")"),
        "raw error string is gone"
    );
    let arm = gui
        .split_once("GuiEvent::LoginFailed(failure) => {")
        .expect("typed failure arm")
        .1;
    let arm = arm.split_once("\n                }\n").expect("arm end").0;
    assert!(
        arm.contains("self.login_status_msg = failure.message();"),
        "{arm}"
    );
    assert!(arm.contains("self.login_failure = Some(failure);"), "{arm}");
    assert!(
        gui.contains("\"Sao chép chi tiết kỹ thuật\""),
        "copy button"
    );
    assert!(gui.contains(".copy_text("), "detail goes to the clipboard");
    let worker = src("src/gui/worker.rs");
    assert!(worker.contains("crate::login_error::LoginFailure::classify(&e)"));
    assert!(
        worker.contains("crate::logger::log_login_failure(&failure.log_line())"),
        "detail reaches the release log"
    );
    assert!(
        !worker.contains("GuiEvent::LoginFailed(e.to_string())"),
        "no raw error reaches the GUI"
    );
}

#[test]
fn log_line_scrubs_secrets_outside_urls_too() {
    let failure = LoginFailure {
        kind: LoginFailureKind::Rejected { code: 7 },
        detail:
            "server error 7: Cookie: zpw_sek=AAA; zpw_enk=BBB imei=CCC password=DDD token: EEE ok"
                .into(),
    };
    let line = failure.log_line();
    for secret in ["AAA", "BBB", "CCC", "DDD", "EEE"] {
        assert!(!line.contains(secret), "{line}");
    }
    assert!(
        line.starts_with("password login failed: Rejected { code: 7 }: server error 7:"),
        "{line}"
    );
    assert!(line.ends_with(" ok"), "{line}");
    assert!(line.chars().count() <= DETAIL_MAX_CHARS + 80, "{line}");
}

#[test]
fn login_failure_log_appends_and_rotates() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("login_errors.log");
    zalo_rust::logger::append_login_failure_to(&path, "password login failed: Unknown: one");
    zalo_rust::logger::append_login_failure_to(&path, "password login failed: Unknown: two");
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 2, "{text}");
    assert!(
        text.lines()
            .all(|l| l.starts_with('[') && l.contains("password login failed")),
        "{text}"
    );
    std::fs::write(
        &path,
        "x".repeat(zalo_rust::logger::LOGIN_LOG_MAX_BYTES as usize + 1),
    )
    .unwrap();
    zalo_rust::logger::append_login_failure_to(&path, "password login failed: Unknown: three");
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(text.lines().count(), 1, "rotated: {}", text.len());
}

#[test]
fn classify_and_log_line_scrub_json_quoted_auth_and_proxy_credentials() {
    let err = anyhow::anyhow!(
        "socks5h://alice:s3cr3t@10.0.0.1:1080 failed: {{\"zpw_sek\": \"SEK999\", \"password\": \"PW888\"}} Authorization: Bearer TOK777"
    );
    let failure = LoginFailure::classify(&err);
    for secret in ["alice", "s3cr3t", "SEK999", "PW888", "TOK777"] {
        assert!(
            !failure.detail.contains(secret),
            "detail leaked {secret}: {}",
            failure.detail
        );
        let line = failure.log_line();
        assert!(!line.contains(secret), "log_line leaked {secret}: {line}");
    }
}
