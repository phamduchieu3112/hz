//! E2 (A4): a stuck or half-open `zpw_ws` connection must be detected and replaced.
//!
//! The socket driver runs over `tokio::io::duplex` against an in-memory fake server, under a
//! paused tokio clock: no TCP socket is opened and no real time passes.

use std::collections::HashMap;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{accept_async, client_async, WebSocketStream};

use zalo_rust::socket::{
    after_exit, classify_auth_rejection, decode_frame, drive_connection, encode_frame,
    jittered_delay, run_link_loop, with_handshake_deadline, LinkStatus, LoopAction, SocketExit,
    SocketRole, CMD_AUTHEN, CMD_PING, HANDSHAKE_TIMEOUT, STALL_TIMEOUT,
};

type Server = WebSocketStream<tokio::io::DuplexStream>;
type Client = WebSocketStream<tokio::io::DuplexStream>;

async fn pair() -> (Client, Server) {
    let (client_io, server_io) = tokio::io::duplex(1 << 20);
    let server = tokio::spawn(async move { accept_async(server_io).await });
    let (client, _resp) = client_async("ws://fake.invalid/", client_io)
        .await
        .expect("in-memory handshake");
    let server = server.await.expect("join").expect("accept");
    (client, server)
}

fn authen_frame(error_code: i64) -> Message {
    let body = json!({ "error_code": error_code }).to_string();
    let envelope = json!({ "encrypt": 0, "data": body });
    Message::Binary(encode_frame(CMD_AUTHEN, 1, 1, Some(&envelope)))
}

fn ping_frame() -> Message {
    let envelope = json!({ "encrypt": 0, "data": "{}" });
    Message::Binary(encode_frame(CMD_PING, 1, 1, Some(&envelope)))
}

struct Run {
    exit: tokio::task::JoinHandle<(SocketExit, tokio::time::Instant)>,
    status: watch::Receiver<LinkStatus>,
    _events: mpsc::UnboundedReceiver<zalo_rust::socket::WsEvent>,
}

fn start(client: Client) -> Run {
    start_with_deadline(client, tokio::time::Instant::now() + HANDSHAKE_TIMEOUT)
}

fn start_with_deadline(client: Client, deadline: tokio::time::Instant) -> Run {
    let (tx, events) = mpsc::unbounded_channel();
    let (status_tx, status) = watch::channel(LinkStatus::Connecting);
    let exit = tokio::spawn(async move {
        let mut cursors = HashMap::new();
        let mut authed_at = None;
        let exit = drive_connection(
            client,
            &tx,
            SocketRole::Passive,
            &mut cursors,
            &mut authed_at,
            deadline,
            &status_tx,
        )
        .await;
        (exit, tokio::time::Instant::now())
    });
    Run {
        exit,
        status,
        _events: events,
    }
}

/// Join a driver under an independent virtual-time bound, so a broken deadline fails the test
/// instead of hanging it.
async fn bounded<T>(h: tokio::task::JoinHandle<T>) -> T {
    tokio::time::timeout(Duration::from_secs(600), h)
        .await
        .expect("driver did not end within the bound")
        .expect("join")
}

#[test]
fn constants_match_the_plan() {
    assert_eq!(HANDSHAKE_TIMEOUT, Duration::from_secs(15));
    assert_eq!(STALL_TIMEOUT, Duration::from_secs(45));
}

#[test]
fn jitter_stays_between_half_and_full_backoff() {
    assert_eq!(jittered_delay(8, 0.0), Duration::from_secs(4));
    assert_eq!(jittered_delay(8, 0.5), Duration::from_secs(6));
    assert!(jittered_delay(8, 0.999) < Duration::from_secs(8));
    assert!(jittered_delay(8, 0.999) >= Duration::from_millis(7_900));
    // Out-of-range or non-finite input is clamped, never panics or exceeds the backoff.
    assert_eq!(jittered_delay(8, -3.0), Duration::from_secs(4));
    assert!(jittered_delay(8, 7.0) <= Duration::from_secs(8));
    assert_eq!(jittered_delay(8, f64::NAN), Duration::from_secs(4));
    assert_eq!(jittered_delay(0, 0.7), Duration::ZERO);
    assert_eq!(jittered_delay(1, 0.0), Duration::from_millis(500));
}

#[test]
fn only_auth_error_codes_stop_the_reconnect_loop() {
    assert_eq!(
        classify_auth_rejection(600),
        SocketExit::AuthRejected { code: 600 }
    );
    assert_eq!(
        classify_auth_rejection(-102),
        SocketExit::AuthRejected { code: -102 }
    );
    assert!(matches!(
        classify_auth_rejection(3002),
        SocketExit::Transport(_)
    ));
    assert!(matches!(
        classify_auth_rejection(1),
        SocketExit::Transport(_)
    ));

    assert_eq!(
        after_exit(&SocketExit::AuthRejected { code: 600 }),
        LoopAction::Stop
    );
    for exit in [
        SocketExit::Closed("eof".into()),
        SocketExit::Transport("x".into()),
        SocketExit::HandshakeTimeout,
        SocketExit::Stalled { silent_ms: 45_000 },
    ] {
        assert_eq!(after_exit(&exit), LoopAction::Reconnect, "{exit:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn deadline_wrapper_times_out_a_hung_connect() {
    let deadline = tokio::time::Instant::now() + HANDSHAKE_TIMEOUT;
    let start = tokio::time::Instant::now();
    let r: Result<(), SocketExit> =
        with_handshake_deadline(std::future::pending::<()>(), deadline).await;
    assert_eq!(r, Err(SocketExit::HandshakeTimeout));
    assert_eq!(start.elapsed(), HANDSHAKE_TIMEOUT);

    let ok = with_handshake_deadline(async { 7 }, deadline).await;
    assert_eq!(ok, Ok(7));
}

#[tokio::test(start_paused = true)]
async fn missing_authen_frame_is_a_handshake_timeout() {
    let (client, server) = pair().await;
    let t0 = tokio::time::Instant::now();
    let run = start(client);
    let (exit, at) = bounded(run.exit).await;
    drop(server);
    assert_eq!(exit, SocketExit::HandshakeTimeout);
    assert_eq!(at - t0, HANDSHAKE_TIMEOUT);
    assert_eq!(*run.status.borrow(), LinkStatus::Connecting);
}

#[tokio::test(start_paused = true)]
async fn silence_after_auth_is_a_stall() {
    let (client, mut server) = pair().await;
    let run = start(client);
    server.send(authen_frame(0)).await.expect("send authen");
    let mut status = run.status.clone();
    status
        .wait_for(|s| *s == LinkStatus::Online)
        .await
        .expect("online");
    let authed = tokio::time::Instant::now();
    // Keep the server alive but silent; drain the client's pings so the pipe never fills.
    let keep = tokio::spawn(async move { while server.next().await.is_some() {} });
    let (exit, at) = bounded(run.exit).await;
    keep.abort();
    assert!(matches!(exit, SocketExit::Stalled { .. }), "{exit:?}");
    let waited = at - authed;
    assert!(waited >= STALL_TIMEOUT, "{waited:?}");
    assert!(
        waited < STALL_TIMEOUT + Duration::from_secs(1),
        "{waited:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn regular_traffic_keeps_the_link_alive() {
    let (client, mut server) = pair().await;
    let run = start(client);
    server.send(authen_frame(0)).await.expect("send authen");
    let (mut sink, mut stream) = server.split();
    let _drain = tokio::spawn(async move { while stream.next().await.is_some() {} });
    let feeder = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(20)).await;
            if sink.send(ping_frame()).await.is_err() {
                break;
            }
        }
    });
    let r = tokio::time::timeout(Duration::from_secs(120), run.exit).await;
    feeder.abort();
    assert!(
        r.is_err(),
        "driver exited although frames kept arriving: {r:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn auth_error_code_is_a_typed_rejection() {
    let (client, mut server) = pair().await;
    let run = start(client);
    server.send(authen_frame(600)).await.expect("send authen");
    let (exit, _) = bounded(run.exit).await;
    assert_eq!(exit, SocketExit::AuthRejected { code: 600 });
    assert_ne!(*run.status.borrow(), LinkStatus::Online);
}

#[tokio::test(start_paused = true)]
async fn unrelated_auth_error_code_keeps_reconnecting() {
    let (client, mut server) = pair().await;
    let run = start(client);
    server.send(authen_frame(3002)).await.expect("send authen");
    let (exit, _) = bounded(run.exit).await;
    assert!(matches!(exit, SocketExit::Transport(_)), "{exit:?}");
    assert_eq!(after_exit(&exit), LoopAction::Reconnect);
}

#[tokio::test(start_paused = true)]
async fn server_close_is_reported_as_closed() {
    let (client, mut server) = pair().await;
    let run = start(client);
    server.send(authen_frame(0)).await.expect("send authen");
    server.close(None).await.expect("close");
    let keep = tokio::spawn(async move { while server.next().await.is_some() {} });
    let (exit, _) = bounded(run.exit).await;
    keep.abort();
    assert!(matches!(exit, SocketExit::Closed(_)), "{exit:?}");
}

async fn pair_with_buffer(buf: usize) -> (Client, Server) {
    let (client_io, server_io) = tokio::io::duplex(buf);
    let server = tokio::spawn(async move { accept_async(server_io).await });
    let (client, _resp) = client_async("ws://fake.invalid/", client_io)
        .await
        .expect("in-memory handshake");
    let server = server.await.expect("join").expect("accept");
    (client, server)
}

fn authen_with_queues(queues: &[(u16, u8)]) -> Message {
    let q: Vec<_> = queues
        .iter()
        .map(|(c, s)| json!({ "cmd": c, "subCmd": s }))
        .collect();
    let body = json!({ "error_code": 0, "data": { "ctrl_qCmds": q } }).to_string();
    let envelope = json!({ "encrypt": 0, "data": body });
    Message::Binary(encode_frame(CMD_AUTHEN, 1, 1, Some(&envelope)))
}

fn authen_raw(body: &str) -> Message {
    let envelope = json!({ "encrypt": 0, "data": body });
    Message::Binary(encode_frame(CMD_AUTHEN, 1, 1, Some(&envelope)))
}

#[tokio::test(start_paused = true)]
async fn a_peer_that_stops_reading_cannot_wedge_the_driver() {
    // Tiny pipe: the queue pulls sent right after AUTHEN fill it and the write blocks,
    // because the server never reads again.
    let (client, mut server) = pair_with_buffer(256).await;
    let run = start(client);
    let queues: Vec<(u16, u8)> = (0..40).map(|i| (600 + i, 1)).collect();
    server
        .send(authen_with_queues(&queues))
        .await
        .expect("send authen");
    let authed = tokio::time::Instant::now();
    let (exit, at) = tokio::time::timeout(STALL_TIMEOUT * 2, run.exit)
        .await
        .expect("a blocked write must not wedge the driver")
        .expect("join");
    drop(server);
    assert!(matches!(exit, SocketExit::Stalled { .. }), "{exit:?}");
    let waited = at - authed;
    assert!(waited >= STALL_TIMEOUT, "{waited:?}");
    // The stall deadline plus the bounded close, not forever.
    assert!(
        waited <= STALL_TIMEOUT + Duration::from_secs(3),
        "{waited:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn a_slow_connect_leaves_only_the_rest_of_the_deadline_for_authen() {
    let t0 = tokio::time::Instant::now();
    let deadline = t0 + HANDSHAKE_TIMEOUT;
    tokio::time::sleep(Duration::from_secs(14)).await;
    let (client, server) = pair().await;
    let run = start_with_deadline(client, deadline);
    let (exit, at) = bounded(run.exit).await;
    drop(server);
    assert_eq!(exit, SocketExit::HandshakeTimeout);
    assert_eq!(at - t0, HANDSHAKE_TIMEOUT);
}

#[tokio::test(start_paused = true)]
async fn frames_before_authen_do_not_extend_the_handshake_deadline() {
    let (client, mut server) = pair().await;
    let t0 = tokio::time::Instant::now();
    let run = start(client);
    let feeder = tokio::spawn(async move {
        loop {
            tokio::time::sleep(Duration::from_secs(5)).await;
            if server.send(ping_frame()).await.is_err() {
                break;
            }
        }
    });
    let (exit, at) = tokio::time::timeout(HANDSHAKE_TIMEOUT * 4, run.exit)
        .await
        .expect("pre-auth frames must not extend the deadline")
        .expect("join");
    feeder.abort();
    assert_eq!(exit, SocketExit::HandshakeTimeout);
    assert_eq!(at - t0, HANDSHAKE_TIMEOUT);
}

#[tokio::test(start_paused = true)]
async fn unusable_authen_codes_never_count_as_a_refused_session() {
    for body in [
        r#"{"data":{}}"#,
        r#"{"error_code":"600"}"#,
        r#"{"error_code":null}"#,
        "not json",
    ] {
        let (client, mut server) = pair().await;
        let run = start(client);
        server.send(authen_raw(body)).await.expect("send authen");
        let (exit, _) = bounded(run.exit).await;
        assert!(matches!(exit, SocketExit::Transport(_)), "{body}: {exit:?}");
        assert_eq!(after_exit(&exit), LoopAction::Reconnect, "{body}");
        assert_ne!(*run.status.borrow(), LinkStatus::Online, "{body}");
    }
}

#[test]
fn transport_details_stay_out_of_display_and_debug() {
    let exit = SocketExit::Transport("wss://ws1-msg.chat.zalo.me/?zpw_sek=SECRET".into());
    assert_eq!(exit.to_string(), "transport error");
    let dbg = format!("{exit:?}");
    assert!(!dbg.contains("SECRET") && !dbg.contains("zalo.me"), "{dbg}");
}

#[tokio::test(start_paused = true)]
async fn a_frame_is_delivered_before_its_follow_up_write_can_block() {
    // The follow-up `get_msg` echoes a large id list, so it cannot fit the pipe while the
    // server is not reading: the frame that asked for it must still reach the consumer.
    let (client, mut server) = pair_with_buffer(1024).await;
    let (tx, mut events) = mpsc::unbounded_channel();
    let (status_tx, _status) = watch::channel(LinkStatus::Connecting);
    let deadline = tokio::time::Instant::now() + HANDSHAKE_TIMEOUT;
    let run = tokio::spawn(async move {
        let mut cursors = HashMap::new();
        let mut authed_at = None;
        let exit = drive_connection(
            client,
            &tx,
            SocketRole::Passive,
            &mut cursors,
            &mut authed_at,
            deadline,
            &status_tx,
        )
        .await;
        (exit, cursors)
    });
    server.send(authen_frame(0)).await.expect("send authen");
    let ids: Vec<u64> = (0..2000).collect();
    let env = json!({
        "encrypt": 0,
        "data": { "queueId": "q", "ids": ids, "more": 1, "lastActionId": "88" }
    });
    let has_msg = zalo_rust::socket::CMD_HAS_MSG;
    server
        .send(Message::Binary(encode_frame(has_msg, 0, 1, Some(&env))))
        .await
        .expect("send frame");
    let (exit, cursors) = tokio::time::timeout(STALL_TIMEOUT * 2, run)
        .await
        .expect("driver ends")
        .expect("join");
    drop(server);
    assert!(matches!(exit, SocketExit::Stalled { .. }), "{exit:?}");
    let mut delivered = Vec::new();
    while let Ok(ev) = events.try_recv() {
        delivered.push(ev.cmd);
    }
    assert!(delivered.contains(&has_msg), "{delivered:?}");
    assert_eq!(cursors.get(&(has_msg, 0)), Some(&json!("88")));
}

#[tokio::test(start_paused = true)]
async fn reconnect_loop_rotates_endpoints_keeps_cursors_and_reports_rejection() {
    use std::sync::{Arc, Mutex};
    use tokio_tungstenite::tungstenite::protocol::frame::coding::CloseCode;
    use tokio_tungstenite::tungstenite::protocol::CloseFrame;

    let endpoints: Arc<Mutex<Vec<usize>>> = Arc::default();
    let seen_last_id: Arc<Mutex<Option<serde_json::Value>>> = Arc::default();
    let attempt = Arc::new(std::sync::atomic::AtomicUsize::new(0));

    let connect = {
        let endpoints = endpoints.clone();
        let seen_last_id = seen_last_id.clone();
        let attempt = attempt.clone();
        move |idx: usize, _deadline: tokio::time::Instant| {
            endpoints.lock().expect("lock").push(idx);
            let n = attempt.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
            let seen_last_id = seen_last_id.clone();
            async move {
                let (client, mut server) = pair().await;
                tokio::spawn(async move {
                    match n {
                        0 => {
                            // Authenticate, deliver a cursor for queue 603_1, then be told
                            // this shard does not host the session.
                            let _ = server.send(authen_with_queues(&[(603, 1)])).await;
                            let env = json!({ "encrypt": 0, "data": { "lastActionId": "77" } });
                            let _ = server
                                .send(Message::Binary(encode_frame(603, 1, 1, Some(&env))))
                                .await;
                            tokio::time::sleep(Duration::from_secs(1)).await;
                            let _ = server
                                .close(Some(CloseFrame {
                                    code: CloseCode::from(3002),
                                    reason: "".into(),
                                }))
                                .await;
                            while server.next().await.is_some() {}
                        }
                        1 => {
                            // The pull after reconnecting must resume from the cursor.
                            let _ = server.send(authen_with_queues(&[(603, 1)])).await;
                            while let Some(Ok(Message::Binary(b))) = server.next().await {
                                if let Some((_, 603, 1, body)) = decode_frame(&b) {
                                    *seen_last_id.lock().expect("lock") =
                                        body.get("lastId").cloned();
                                    break;
                                }
                            }
                            let _ = server.close(None).await;
                            while server.next().await.is_some() {}
                        }
                        _ => {
                            let _ = server.send(authen_frame(600)).await;
                            while server.next().await.is_some() {}
                        }
                    }
                });
                Ok::<_, SocketExit>(client)
            }
        }
    };

    let (tx, mut events) = mpsc::unbounded_channel();
    let (status_tx, status) = watch::channel(LinkStatus::Connecting);
    let task = tokio::spawn(async move {
        run_link_loop(connect, &tx, SocketRole::Passive, None, &status_tx).await
    });
    // Drain events until the loop drops its sender.
    tokio::time::timeout(Duration::from_secs(600), async {
        while events.recv().await.is_some() {}
    })
    .await
    .expect("the loop must stop after the refusal");
    let exit = task.await.expect("join");

    assert_eq!(exit, SocketExit::AuthRejected { code: 600 });
    assert_eq!(*status.borrow(), LinkStatus::AuthRejected { code: 600 });
    assert_eq!(*endpoints.lock().expect("lock"), vec![0, 1, 2]);
    assert_eq!(
        *seen_last_id.lock().expect("lock"),
        Some(serde_json::Value::String("77".into()))
    );
}

#[tokio::test(start_paused = true)]
async fn dropping_the_receiver_ends_the_loop_during_connect() {
    let (tx, events) = mpsc::unbounded_channel();
    let (status_tx, _status) = watch::channel(LinkStatus::Connecting);
    let connect = |_idx: usize, _d: tokio::time::Instant| async {
        std::future::pending::<Result<Client, SocketExit>>().await
    };
    let task = tokio::spawn(async move {
        run_link_loop(connect, &tx, SocketRole::Passive, None, &status_tx).await
    });
    tokio::time::sleep(Duration::from_secs(1)).await;
    drop(events);
    let exit = tokio::time::timeout(Duration::from_secs(1), task)
        .await
        .expect("loop must stop promptly")
        .expect("join");
    assert!(matches!(exit, SocketExit::Closed(_)), "{exit:?}");
}

#[test]
fn refused_credentials_wait_out_a_doubling_cooldown() {
    use zalo_rust::socket::{
        auth_rejection_cooldown, RefusedCredentials, AUTH_REJECTION_COOLDOWN,
        MAX_AUTH_REJECTION_COOLDOWN,
    };
    assert_eq!(auth_rejection_cooldown(0), AUTH_REJECTION_COOLDOWN);
    assert_eq!(auth_rejection_cooldown(1), AUTH_REJECTION_COOLDOWN);
    assert_eq!(auth_rejection_cooldown(2), AUTH_REJECTION_COOLDOWN * 2);
    assert_eq!(
        auth_rejection_cooldown(4),
        MAX_AUTH_REJECTION_COOLDOWN.min(AUTH_REJECTION_COOLDOWN * 8)
    );
    assert_eq!(
        auth_rejection_cooldown(u32::MAX),
        MAX_AUTH_REJECTION_COOLDOWN
    );

    let now = tokio::time::Instant::now();
    let first = RefusedCredentials::after_refusal(None, "100", "sek-a", now);
    assert_eq!(first.strikes(), 1);
    assert!(first.holds("100", "sek-a", now));
    assert!(first.holds(
        "100",
        "sek-a",
        now + AUTH_REJECTION_COOLDOWN - Duration::from_millis(1)
    ));
    assert!(
        !first.holds("100", "sek-a", now + AUTH_REJECTION_COOLDOWN),
        "cooldown ends"
    );
    assert!(
        !first.holds("100", "sek-b", now),
        "a new cookie starts at once"
    );
    assert!(
        !first.holds("200", "sek-a", now),
        "another account starts at once"
    );

    let second = RefusedCredentials::after_refusal(Some(&first), "100", "sek-a", now);
    assert_eq!(second.strikes(), 2, "same credentials count up");
    assert!(second.holds("100", "sek-a", now + AUTH_REJECTION_COOLDOWN));
    let other = RefusedCredentials::after_refusal(Some(&second), "100", "sek-b", now);
    assert_eq!(other.strikes(), 1, "new credentials start over");

    let shown = format!("{second:?}");
    assert!(
        !shown.contains("100") && !shown.contains("sek-a"),
        "{shown}"
    );
}

/// The GUI worker reads no clock itself (invariant R7): it asks `socket.rs` through the
/// `_now` helpers, which keep the same cooldown.
#[tokio::test]
async fn the_worker_uses_the_clock_reading_refusal_helpers() {
    let refused = zalo_rust::socket::RefusedCredentials::after_refusal_now(None, "100", "sek-a");
    assert!(refused.holds_now("100", "sek-a"));
    assert!(!refused.holds_now("100", "sek-b"));
    let worker = std::fs::read_to_string("src/gui/worker.rs")
        .expect("worker")
        .replace("\r\n", "\n");
    assert!(worker.contains(".is_some_and(|r| r.holds_now(&cur_uin, &cur_sek))"));
    assert!(worker.contains("RefusedCredentials::after_refusal_now("));
    assert!(!worker.contains("tokio::time::Instant::now()"));
}
