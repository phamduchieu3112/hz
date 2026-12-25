//! MCP/REST tools for unread threads, marking a thread read, sending a local file, plus the store queries behind them. No test touches the network:
//! every call that would reach Zalo is rejected by validation first.

use serde_json::{json, Value};
use std::path::PathBuf;
use std::sync::Arc;
use tokio::sync::Mutex;
use zalo_rust::api_mcp::{handle_mcp_request, handle_mcp_request_bound, resolve_mcp_send_file};
use zalo_rust::session::{LoginInfo, Session};
use zalo_rust::store::{MessageStore, StoredMessage, StoredThread};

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

fn logged_in_session(uin: &str) -> Arc<Mutex<Session>> {
    let mut session = Session::new(false, false, false).unwrap();
    session.login = Some(LoginInfo {
        uin: uin.into(),
        display_name: "Owner".into(),
        zpw_sek: format!("sek_{uin}"),
        ..Default::default()
    });
    session.zpw_sek = Some(format!("sek_{uin}"));
    Arc::new(Mutex::new(session))
}

fn tool_call(name: &str, arguments: Value) -> Value {
    json!({
        "jsonrpc": "2.0", "id": 1, "method": "tools/call",
        "params": { "name": name, "arguments": arguments }
    })
}

fn tool_payload(response: &Value) -> Value {
    let text = response["result"]["content"][0]["text"].as_str().unwrap();
    serde_json::from_str(text).unwrap()
}

#[tokio::test]
async fn mcp_lists_the_scheduled_message_tools() {
    let session = Arc::new(Mutex::new(Session::new(false, false, false).unwrap()));
    let req = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let response = handle_mcp_request(&session, &req, "").await.unwrap();
    let names: Vec<&str> = response["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    assert!(names.contains(&"zalo_list_scheduled"));
    assert!(names.contains(&"zalo_cancel_scheduled"));
}

#[tokio::test]
async fn mcp_scheduled_tools_list_cancel_and_respect_thread_binding() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.db");
    let db = path.to_str().unwrap();
    MessageStore::open(db)
        .unwrap()
        .ensure_profile_owner("owner-1")
        .unwrap();
    let session = logged_in_session("owner-1");

    let mut ids = Vec::new();
    for thread in ["thread-a", "thread-b"] {
        let req = tool_call(
            "zalo_schedule_message",
            json!({ "to_id": thread, "text": format!("hi {thread}"), "when": "+30m" }),
        );
        let response = handle_mcp_request(&session, &req, db).await.unwrap();
        assert_eq!(response["result"]["isError"], false, "{response}");
        ids.push(tool_payload(&response)["scheduled"]["id"].as_i64().unwrap());
    }

    let all = handle_mcp_request(&session, &tool_call("zalo_list_scheduled", json!({})), db)
        .await
        .unwrap();
    assert_eq!(tool_payload(&all)["scheduled"].as_array().unwrap().len(), 2);

    let only_a = handle_mcp_request(
        &session,
        &tool_call("zalo_list_scheduled", json!({ "thread_id": "thread-a" })),
        db,
    )
    .await
    .unwrap();
    let only_a = tool_payload(&only_a);
    assert_eq!(only_a["scheduled"].as_array().unwrap().len(), 1);
    assert_eq!(only_a["scheduled"][0]["thread_id"], "thread-a");

    let bound: Option<String> = Some("thread-a".into());
    let bound_list = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_list_scheduled", json!({})),
        db,
        &bound,
    )
    .await
    .unwrap();
    let bound_list = tool_payload(&bound_list);
    assert_eq!(bound_list["scheduled"].as_array().unwrap().len(), 1);
    assert_eq!(bound_list["scheduled"][0]["thread_id"], "thread-a");

    let wrong = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_list_scheduled", json!({ "thread_id": "thread-b" })),
        db,
        &bound,
    )
    .await
    .unwrap();
    assert_eq!(wrong["result"]["isError"], true);
    assert!(tool_payload(&wrong)["error"]
        .as_str()
        .unwrap()
        .contains("wrong_thread"));

    let foreign_cancel = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_cancel_scheduled", json!({ "id": ids[1] })),
        db,
        &bound,
    )
    .await
    .unwrap();
    assert_eq!(foreign_cancel["result"]["isError"], true);

    let other = logged_in_session("owner-2");
    for req in [
        tool_call("zalo_list_scheduled", json!({})),
        tool_call("zalo_cancel_scheduled", json!({"id": ids[0]})),
    ] {
        let response = handle_mcp_request(&other, &req, db).await.unwrap();
        assert_eq!(response["error"]["code"], -32000);
        assert!(response.get("result").is_none());
    }

    let own_cancel = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_cancel_scheduled", json!({ "id": ids[0].to_string() })),
        db,
        &bound,
    )
    .await
    .unwrap();
    assert_eq!(own_cancel["result"]["isError"], false, "{own_cancel}");
    assert_eq!(tool_payload(&own_cancel)["cancelled"], true);

    let remaining = handle_mcp_request(&session, &tool_call("zalo_list_scheduled", json!({})), db)
        .await
        .unwrap();
    let remaining = tool_payload(&remaining);
    assert_eq!(remaining["scheduled"].as_array().unwrap().len(), 1);
    assert_eq!(remaining["scheduled"][0]["id"], ids[1]);

    let invalid = handle_mcp_request(
        &session,
        &tool_call("zalo_cancel_scheduled", json!({ "id": "abc" })),
        db,
    )
    .await
    .unwrap();
    assert_eq!(invalid["result"]["isError"], true);
}

#[tokio::test]
async fn mcp_unread_mark_read_and_send_file_tools_validate_before_network() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.db");
    let db = path.to_str().unwrap();
    {
        let mut store = MessageStore::open(db).unwrap();
        store.ensure_profile_owner("owner-1").unwrap();
        for (tid, read) in [("thread-a", "10"), ("thread-b", "10")] {
            store
                .upsert_thread(&StoredThread {
                    thread_id: tid.into(),
                    name: tid.into(),
                    last_read_msg_id: read.into(),
                    ..Default::default()
                })
                .unwrap();
            store
                .upsert_message(&StoredMessage {
                    msg_id: if tid == "thread-a" {
                        "11".into()
                    } else {
                        "12".into()
                    },
                    thread_id: tid.into(),
                    sender_id: "lan".into(),
                    sender_name: "Lan".into(),
                    text: format!("chưa đọc {tid}"),
                    msg_type: "webchat".into(),
                    ts: if tid == "thread-a" { 2 } else { 1 },
                    is_outgoing: false,
                    raw_json: "{}".into(),
                })
                .unwrap();
        }
    }
    let session = logged_in_session("owner-1");

    let req = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/list" });
    let listed = handle_mcp_request(&session, &req, db).await.unwrap();
    let names: Vec<&str> = listed["result"]["tools"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|tool| tool["name"].as_str())
        .collect();
    for tool in ["zalo_list_unread", "zalo_mark_read", "zalo_send_file"] {
        assert!(names.contains(&tool), "{tool}");
    }

    let unread = handle_mcp_request(&session, &tool_call("zalo_list_unread", json!({})), db)
        .await
        .unwrap();
    let unread = tool_payload(&unread);
    assert_eq!(unread["total_unread"], 2);
    assert_eq!(unread["threads"][0]["thread_id"], "thread-a");

    let bound: Option<String> = Some("thread-b".into());
    let scoped = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_list_unread", json!({})),
        db,
        &bound,
    )
    .await
    .unwrap();
    let scoped = tool_payload(&scoped);
    assert_eq!(scoped["threads"].as_array().unwrap().len(), 1);
    assert_eq!(scoped["threads"][0]["thread_id"], "thread-b");

    let wrong = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_mark_read", json!({ "thread_id": "thread-a" })),
        db,
        &bound,
    )
    .await
    .unwrap();
    assert!(tool_payload(&wrong)["error"]
        .as_str()
        .unwrap()
        .contains("wrong_thread"));

    let bad_id = handle_mcp_request(
        &session,
        &tool_call(
            "zalo_mark_read",
            json!({ "thread_id": "thread-a", "msg_id": "abc" }),
        ),
        db,
    )
    .await
    .unwrap();
    assert_eq!(bad_id["result"]["isError"], true);

    let no_history = handle_mcp_request(
        &session,
        &tool_call("zalo_mark_read", json!({ "thread_id": "thread-zzz" })),
        db,
    )
    .await
    .unwrap();
    assert!(tool_payload(&no_history)["error"]
        .as_str()
        .unwrap()
        .contains("Không tìm thấy"));

    let logged_out = Arc::new(Mutex::new(Session::new(false, false, false).unwrap()));
    let need_login = handle_mcp_request(
        &logged_out,
        &tool_call("zalo_mark_read", json!({ "thread_id": "thread-a" })),
        "",
    )
    .await
    .unwrap();
    assert_eq!(need_login["result"]["isError"], true);

    let wrong_file = handle_mcp_request_bound(
        &session,
        &tool_call(
            "zalo_send_file",
            json!({ "to_id": "thread-a", "file_path": "C:\\x.pdf" }),
        ),
        db,
        &bound,
    )
    .await
    .unwrap();
    assert!(tool_payload(&wrong_file)["error"]
        .as_str()
        .unwrap()
        .contains("wrong_thread"));

    if std::env::var_os(zalo_rust::api_mcp::MCP_FILE_ROOTS_ENV).is_none() {
        let disabled = handle_mcp_request(
            &session,
            &tool_call(
                "zalo_send_file",
                json!({ "to_id": "thread-a", "file_path": db }),
            ),
            db,
        )
        .await
        .unwrap();
        assert_eq!(disabled["result"]["isError"], true);
        assert!(tool_payload(&disabled)["error"]
            .as_str()
            .unwrap()
            .contains("HZ_MCP_FILE_ROOTS"));
    }
}

/// A thread-bound MCP client must see its own thread's unread state even when more than 500
/// other threads are unread and newer: the tool used to list the newest 500 threads
/// and filter afterwards, so an older bound thread vanished.
#[tokio::test]
async fn mcp_list_unread_bound_thread_survives_more_than_500_newer_unread_threads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("history.db");
    let db = path.to_str().unwrap();
    {
        let mut store = MessageStore::open(db).unwrap();
        store.ensure_profile_owner("owner-1").unwrap();
        store.conn.execute_batch("BEGIN").unwrap();
        for k in 0..=500i64 {
            let tid = format!("thread-{k:03}");
            store
                .upsert_thread(&StoredThread {
                    thread_id: tid.clone(),
                    name: tid.clone(),
                    last_read_msg_id: "10".into(),
                    ..Default::default()
                })
                .unwrap();
            for j in 0..2i64 {
                store
                    .upsert_message(&StoredMessage {
                        msg_id: (1_000 + k * 10 + j).to_string(),
                        thread_id: tid.clone(),
                        sender_id: "lan".into(),
                        sender_name: "Lan".into(),
                        text: format!("chưa đọc {k} {j}"),
                        msg_type: "webchat".into(),
                        // thread-000 is the oldest of the 501 unread threads.
                        ts: 1_000 + k * 10 + j,
                        is_outgoing: false,
                        raw_json: "{}".into(),
                    })
                    .unwrap();
            }
        }
        store.conn.execute_batch("COMMIT").unwrap();
    }
    let session = logged_in_session("owner-1");

    let bound: Option<String> = Some("thread-000".into());
    let scoped = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_list_unread", json!({})),
        db,
        &bound,
    )
    .await
    .unwrap();
    let scoped = tool_payload(&scoped);
    let threads = scoped["threads"].as_array().unwrap();
    assert_eq!(threads.len(), 1, "{scoped}");
    assert_eq!(threads[0]["thread_id"], "thread-000");
    assert_eq!(threads[0]["unread_count"], 2);
    assert_eq!(scoped["total_unread"], 2);

    let unbound = handle_mcp_request(
        &session,
        &tool_call("zalo_list_unread", json!({ "limit": 3 })),
        db,
    )
    .await
    .unwrap();
    let unbound = tool_payload(&unbound);
    let listed: Vec<&str> = unbound["threads"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|t| t["thread_id"].as_str())
        .collect();
    assert_eq!(listed, ["thread-500", "thread-499", "thread-498"]);

    let quiet: Option<String> = Some("thread-without-messages".into());
    let none = handle_mcp_request_bound(
        &session,
        &tool_call("zalo_list_unread", json!({})),
        db,
        &quiet,
    )
    .await
    .unwrap();
    let none = tool_payload(&none);
    assert_eq!(none["threads"].as_array().unwrap().len(), 0, "{none}");
    assert_eq!(none["total_unread"], 0);
}

#[test]
fn unread_threads_follow_numeric_read_points() {
    let mut store = memory_store();
    for (tid, name, group, read) in [
        ("u1", "Lan", false, "1000"),
        ("nhomA", "Nhóm dự án", true, "99"),
        ("u3", "Không mốc đọc", false, ""),
        ("u4", "Đã đọc hết", false, "5000"),
    ] {
        store
            .upsert_thread(&StoredThread {
                thread_id: tid.into(),
                name: name.into(),
                is_group: group,
                last_read_msg_id: read.into(),
                ..Default::default()
            })
            .unwrap();
    }
    store
        .upsert_message(&msg("999", "u1", "Lan", "cũ", 1, false))
        .unwrap();
    store
        .upsert_message(&msg("1000", "u1", "Lan", "đã đọc", 2, false))
        .unwrap();
    store
        .upsert_message(&msg("1001", "u1", "Lan", "mới 1", 3, false))
        .unwrap();
    store
        .upsert_message(&msg("1002", "u1", "Tôi", "tôi trả lời", 4, true))
        .unwrap();
    store
        .upsert_message(&msg("1003", "u1", "Lan", "mới 2", 5, false))
        .unwrap();
    // `100` > `99` numerically even though "100" < "99" as text.
    store
        .upsert_message(&msg("100", "nhomA", "Hà", "họp lúc 9h", 9, false))
        .unwrap();
    store
        .upsert_message(&msg("2000", "u3", "X", "không tính", 7, false))
        .unwrap();
    store
        .upsert_message(&msg("4999", "u4", "Y", "đã đọc", 8, false))
        .unwrap();

    let unread = store.list_unread_threads(10).unwrap();
    let ids: Vec<&str> = unread.iter().map(|u| u.thread_id.as_str()).collect();
    assert_eq!(ids, ["nhomA", "u1"]);
    assert_eq!(unread[0].unread_count, 1);
    assert!(unread[0].is_group);
    assert_eq!(unread[0].latest_text, "họp lúc 9h");
    assert_eq!(unread[1].unread_count, 2);
    assert_eq!(unread[1].latest_text, "mới 2");
    assert_eq!(unread[1].latest_sender, "Lan");

    assert_eq!(store.list_unread_threads(1).unwrap().len(), 1);

    store.set_thread_read("u1", "1003").unwrap();
    let ids: Vec<String> = store
        .list_unread_threads(10)
        .unwrap()
        .into_iter()
        .map(|u| u.thread_id)
        .collect();
    assert_eq!(ids, ["nhomA"]);

    assert_eq!(
        store.latest_server_message("u1").unwrap(),
        Some(("1003".to_string(), false))
    );
    assert_eq!(
        store.latest_server_message("nhomA").unwrap(),
        Some(("100".to_string(), true))
    );
    assert_eq!(store.latest_server_message("missing").unwrap(), None);
}

fn seed_lookup(store: &mut MessageStore) {
    let threads = [
        ("a", "100"),
        ("b", "200"),
        ("c", ""),
        ("d", "out_1"),
        ("e", "300"),
    ];
    for (tid, read) in threads {
        store
            .upsert_thread(&StoredThread {
                thread_id: tid.into(),
                name: format!("Hội thoại {tid}"),
                last_read_msg_id: read.into(),
                ..Default::default()
            })
            .unwrap();
    }
    let rows: [(&str, &str, i64, bool, &str); 10] = [
        ("a", "101", 5, false, "a1"),
        ("a", "102", 9, false, "a2"),
        ("a", "103", 11, true, "a đi"),
        ("a", "99", 1, false, "a cũ"),
        ("b", "150", 3, false, "b đã đọc"),
        ("c", "500", 4, false, "c không có mốc"),
        ("d", "600", 6, false, "d mốc lạ"),
        ("e", "1000", 7, false, "e dài hơn"),
        ("e", "out_9", 8, false, "e không phải số"),
        ("e", "250", 2, false, "e đã đọc"),
    ];
    for (tid, id, ts, out, text) in rows {
        store
            .upsert_message(&StoredMessage {
                msg_id: id.into(),
                thread_id: tid.into(),
                sender_id: "s".into(),
                sender_name: "Lan".into(),
                text: text.into(),
                msg_type: "webchat".into(),
                ts,
                is_outgoing: out,
                raw_json: "{}".into(),
            })
            .unwrap();
    }
}

#[test]
fn unread_thread_matches_the_list_entry_for_every_thread() {
    let mut store = MessageStore::open(":memory:").unwrap();
    seed_lookup(&mut store);
    let listed = store.list_unread_threads(500).unwrap();
    let ids: Vec<&str> = listed.iter().map(|t| t.thread_id.as_str()).collect();
    assert_eq!(ids, ["a", "e"]);
    for tid in ["a", "b", "c", "d", "e", "missing"] {
        let one = store.unread_thread(tid).unwrap();
        let expected = listed.iter().find(|t| t.thread_id == tid).cloned();
        assert_eq!(one, expected, "{tid}");
    }
    let a = store.unread_thread("a").unwrap().unwrap();
    assert_eq!(
        (a.unread_count, a.latest_ts, a.latest_text.as_str()),
        (2, 9, "a2")
    );
}

#[test]
fn send_file_paths_are_confined_to_allowed_roots() {
    let sandbox = tempfile::tempdir().unwrap();
    let allowed = sandbox.path().join("gui_di");
    let outside = sandbox.path().join("rieng_tu");
    let data_dir = sandbox.path().join("data");
    for dir in [&allowed, &outside, &data_dir, &data_dir.join("exports")] {
        std::fs::create_dir_all(dir).unwrap();
    }
    let write = |path: PathBuf, bytes: &[u8]| {
        std::fs::write(&path, bytes).unwrap();
        path
    };
    let report = write(allowed.join("bao cao.pdf"), b"%PDF-1.7");
    let empty = write(allowed.join("trong.txt"), b"");
    let session = write(allowed.join("session.json"), b"{}");
    let db = write(allowed.join("backup_history.db"), b"x");
    let secret = write(outside.join("mat_khau.txt"), b"x");
    let in_data = write(data_dir.join("ghi_chu.txt"), b"x");
    let export = write(data_dir.join("exports").join("xuat.csv"), b"a,b");

    let roots = vec![allowed.clone()];
    let ok = resolve_mcp_send_file(report.to_str().unwrap(), &roots, Some(&data_dir)).unwrap();
    assert_eq!(ok, std::fs::canonicalize(&report).unwrap());
    // Quoted paths (as pasted from Windows Explorer "Copy as path") are accepted.
    let quoted = format!("\"{}\"", report.display());
    assert!(resolve_mcp_send_file(&quoted, &roots, Some(&data_dir)).is_ok());

    let reject = |raw: &str, roots: &[PathBuf]| {
        resolve_mcp_send_file(raw, roots, Some(&data_dir)).unwrap_err()
    };
    assert!(reject(report.to_str().unwrap(), &[]).contains("HZ_MCP_FILE_ROOTS"));
    assert!(reject("bao cao.pdf", &roots).contains("tuyệt đối"));
    assert!(reject(secret.to_str().unwrap(), &roots).contains("ngoài thư mục"));
    let traversal = allowed.join("..").join("rieng_tu").join("mat_khau.txt");
    assert!(reject(traversal.to_str().unwrap(), &roots).contains("ngoài thư mục"));
    assert!(reject(session.to_str().unwrap(), &roots).contains("nhạy cảm"));
    assert!(reject(db.to_str().unwrap(), &roots).contains("nhạy cảm"));
    assert!(reject(empty.to_str().unwrap(), &roots).contains("rỗng"));
    assert!(reject(allowed.to_str().unwrap(), &roots).contains("không phải là tệp"));
    let missing = allowed.join("khong_co.pdf");
    assert!(reject(missing.to_str().unwrap(), &roots).contains("Không tìm thấy"));
    let stream = format!("{}:an", report.display());
    assert!(reject(&stream, &roots).contains("không hợp lệ"));

    // The data directory is off-limits through a broad root, but a dedicated sub-folder works.
    let broad = vec![sandbox.path().to_path_buf()];
    assert!(reject(in_data.to_str().unwrap(), &broad).contains("ngoài thư mục"));
    assert!(resolve_mcp_send_file(export.to_str().unwrap(), &broad, Some(&data_dir)).is_err());
    let exports_root = vec![data_dir.join("exports")];
    assert!(
        resolve_mcp_send_file(export.to_str().unwrap(), &exports_root, Some(&data_dir)).is_ok()
    );

    #[cfg(unix)]
    {
        let link = allowed.join("lien_ket.txt");
        std::os::unix::fs::symlink(&secret, &link).unwrap();
        assert!(reject(link.to_str().unwrap(), &roots).contains("ngoài thư mục"));
    }
}
