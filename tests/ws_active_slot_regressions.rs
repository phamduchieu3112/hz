//! E2 (A4): the global active-socket slot must follow the newest socket task and must not
//! stay "connected" after a stall. One test function, because the slot is process-global.

use std::collections::HashMap;
use std::time::Duration;

use futures_util::{SinkExt, StreamExt};
use serde_json::json;
use tokio::sync::{mpsc, watch};
use tokio_tungstenite::tungstenite::Message;
use tokio_tungstenite::{accept_async, client_async, WebSocketStream};

use zalo_rust::socket::{
    decode_frame, drive_connection, encode_frame, is_connected, register_active_connection_for,
    reserve_active_owner, revoke_active_owner, run_link_loop, send_ws_frame, LinkStatus,
    SocketExit, SocketRole, CMD_AUTHEN, HANDSHAKE_TIMEOUT, STALL_TIMEOUT,
};

type Ws = WebSocketStream<tokio::io::DuplexStream>;

async fn pair() -> (Ws, Ws) {
    let (client_io, server_io) = tokio::io::duplex(1 << 20);
    let server = tokio::spawn(async move { accept_async(server_io).await });
    let (client, _resp) = client_async("ws://fake.invalid/", client_io)
        .await
        .expect("in-memory handshake");
    let server = server.await.expect("join").expect("accept");
    (client, server)
}

fn authen_ok() -> Message {
    let envelope = json!({ "encrypt": 0, "data": json!({ "error_code": 0 }).to_string() });
    Message::Binary(encode_frame(CMD_AUTHEN, 1, 1, Some(&envelope)))
}

#[tokio::test(start_paused = true)]
async fn active_slot_follows_the_newest_owner_and_clears_on_stall() {
    // 1. A late registration by an older owner is refused.
    let old_owner = reserve_active_owner();
    let new_owner = reserve_active_owner();
    let (tx_old, _rx_old) = mpsc::unbounded_channel();
    assert!(register_active_connection_for(old_owner, tx_old).is_none());
    let (tx_new, _rx_new) = mpsc::unbounded_channel();
    let handle = register_active_connection_for(new_owner, tx_new).expect("newest owner");
    assert!(!is_connected(), "registered but not authenticated");
    assert!(handle.mark_authenticated());
    assert!(is_connected());
    // A newer reservation revokes the authenticated slot at once, before its own handshake.
    let _newest = reserve_active_owner();
    assert!(
        !is_connected(),
        "the superseded socket must not stay connected"
    );
    assert!(
        !handle.mark_authenticated(),
        "a revoked handle cannot authenticate again"
    );
    drop(handle);

    // An identity change revokes the authenticated socket before any replacement exists.
    let owner = reserve_active_owner();
    let (tx_a, _rx_a) = mpsc::unbounded_channel();
    let handle = register_active_connection_for(owner, tx_a).expect("owner");
    assert!(handle.mark_authenticated() && is_connected());
    revoke_active_owner();
    assert!(!is_connected(), "revoked on identity change");
    assert!(!handle.mark_authenticated());
    drop(handle);

    // 2. The loop of a superseded owner stops instead of retrying forever.
    let stale = reserve_active_owner();
    let _newer = reserve_active_owner();
    let (tx, _events) = mpsc::unbounded_channel();
    let (status_tx, _status) = watch::channel(LinkStatus::Connecting);
    let connect = |_idx: usize, _d: tokio::time::Instant| async {
        let (client, server) = pair().await;
        tokio::spawn(async move {
            let mut server = server;
            while server.next().await.is_some() {}
        });
        Ok::<_, SocketExit>(client)
    };
    let exit = tokio::time::timeout(
        Duration::from_secs(5),
        run_link_loop(connect, &tx, SocketRole::Active, Some(stale), &status_tx),
    )
    .await
    .expect("superseded loop must stop");
    assert_eq!(exit, SocketExit::Superseded);
    assert!(!is_connected());

    // 2b. Revocation stops an authenticated loop even while its receiver is alive.
    let owner = reserve_active_owner();
    let (tx, _events_alive) = mpsc::unbounded_channel();
    let (status_tx, mut status) = watch::channel(LinkStatus::Connecting);
    let connect = |_idx: usize, _d: tokio::time::Instant| async {
        let (client, mut server) = pair().await;
        tokio::spawn(async move {
            let _ = server.send(authen_ok()).await;
            while server.next().await.is_some() {}
        });
        Ok::<_, SocketExit>(client)
    };
    let run = tokio::spawn(async move {
        run_link_loop(connect, &tx, SocketRole::Active, Some(owner), &status_tx).await
    });
    status
        .wait_for(|s| *s == LinkStatus::Online)
        .await
        .expect("online");
    assert!(is_connected());
    revoke_active_owner();
    let exit = tokio::time::timeout(Duration::from_secs(1), run)
        .await
        .expect("a revoked socket stops at once")
        .expect("join");
    assert_eq!(exit, SocketExit::Superseded);
    assert!(!is_connected());

    // 2c. A frame queued just before revocation is never written: cancellation wins a tie
    // with ready outbound data (repeated, because an unbiased select would pick at random).
    const MARKER_CMD: u16 = 0x7a7a;
    for round in 0..16 {
        let owner = reserve_active_owner();
        let (tx, _events_alive) = mpsc::unbounded_channel();
        let (status_tx, mut status) = watch::channel(LinkStatus::Connecting);
        let (seen_tx, mut seen_rx) = mpsc::unbounded_channel::<Vec<u8>>();
        let connect = move |_idx: usize, _d: tokio::time::Instant| {
            let seen_tx = seen_tx.clone();
            async move {
                let (client, mut server) = pair().await;
                tokio::spawn(async move {
                    let _ = server.send(authen_ok()).await;
                    while let Some(Ok(msg)) = server.next().await {
                        if let Message::Binary(b) = msg {
                            let _ = seen_tx.send(b.to_vec());
                        }
                    }
                });
                Ok::<_, SocketExit>(client)
            }
        };
        let run = tokio::spawn(async move {
            run_link_loop(connect, &tx, SocketRole::Active, Some(owner), &status_tx).await
        });
        status
            .wait_for(|s| *s == LinkStatus::Online)
            .await
            .expect("online");
        assert!(
            send_ws_frame(MARKER_CMD, 1, 1, None),
            "queued on the active socket"
        );
        revoke_active_owner();
        let exit = tokio::time::timeout(Duration::from_secs(1), run)
            .await
            .expect("stops")
            .expect("join");
        assert_eq!(exit, SocketExit::Superseded);
        tokio::time::sleep(Duration::from_millis(50)).await;
        while let Ok(frame) = seen_rx.try_recv() {
            let cmd = decode_frame(&frame).map(|(_, cmd, _, _)| cmd);
            assert_ne!(
                cmd,
                Some(MARKER_CMD),
                "round {round}: written after revocation"
            );
        }
    }

    // 3b. Revocation during the handshake stops the loop of that owner well before the
    // handshake deadline, even while the server withholds AUTHEN.
    let owner = reserve_active_owner();
    let (tx, _events_alive) = mpsc::unbounded_channel();
    let (status_tx, _status) = watch::channel(LinkStatus::Connecting);
    let connect = |_idx: usize, _d: tokio::time::Instant| async {
        let (client, mut server) = pair().await;
        tokio::spawn(async move { while server.next().await.is_some() {} });
        Ok::<_, SocketExit>(client)
    };
    let run = tokio::spawn(async move {
        run_link_loop(connect, &tx, SocketRole::Active, Some(owner), &status_tx).await
    });
    tokio::time::sleep(Duration::from_millis(10)).await;
    revoke_active_owner();
    let exit = tokio::time::timeout(Duration::from_secs(1), run)
        .await
        .expect("a revoked handshake stops at once")
        .expect("join");
    assert_eq!(exit, SocketExit::Superseded);
    assert!(!is_connected());

    // 3. A socket superseded during its handshake does not authenticate.
    let (client, mut server) = pair().await;
    let (tx, _events) = mpsc::unbounded_channel();
    let (status_tx, status) = watch::channel(LinkStatus::Connecting);
    let deadline = tokio::time::Instant::now() + HANDSHAKE_TIMEOUT;
    let run = tokio::spawn(async move {
        let mut cursors = HashMap::new();
        let mut authed_at = None;
        drive_connection(
            client,
            &tx,
            SocketRole::Active,
            &mut cursors,
            &mut authed_at,
            deadline,
            &status_tx,
        )
        .await
    });
    tokio::time::sleep(Duration::from_millis(10)).await;
    let _replacement = reserve_active_owner();
    server.send(authen_ok()).await.expect("send authen");
    let exit = tokio::time::timeout(Duration::from_secs(5), run)
        .await
        .expect("ends")
        .expect("join");
    assert_eq!(exit, SocketExit::Superseded);
    assert_ne!(*status.borrow(), LinkStatus::Online);
    assert!(!is_connected());
    drop(server);

    // 4. A stalled socket is not ready while its close handshake is still blocked.
    let (client_io, server_io) = tokio::io::duplex(256);
    let accept = tokio::spawn(async move { accept_async(server_io).await });
    let (client, _resp) = client_async("ws://fake.invalid/", client_io)
        .await
        .expect("in-memory handshake");
    let mut server = accept.await.expect("join").expect("accept");
    let (tx, _events) = mpsc::unbounded_channel();
    let (status_tx, mut status) = watch::channel(LinkStatus::Connecting);
    let deadline = tokio::time::Instant::now() + HANDSHAKE_TIMEOUT;
    let run = tokio::spawn(async move {
        let mut cursors = HashMap::new();
        let mut authed_at = None;
        drive_connection(
            client,
            &tx,
            SocketRole::Active,
            &mut cursors,
            &mut authed_at,
            deadline,
            &status_tx,
        )
        .await
    });
    let queues: Vec<_> = (0..40u16)
        .map(|i| json!({ "cmd": 600 + i, "subCmd": 1 }))
        .collect();
    let body = json!({ "error_code": 0, "data": { "ctrl_qCmds": queues } }).to_string();
    let env = json!({ "encrypt": 0, "data": body });
    server
        .send(Message::Binary(encode_frame(CMD_AUTHEN, 1, 1, Some(&env))))
        .await
        .expect("send authen");
    status
        .wait_for(|s| *s == LinkStatus::Online)
        .await
        .expect("online");
    // The server never reads again: queue pulls, then the close frame, block on the pipe.
    tokio::time::sleep(STALL_TIMEOUT + Duration::from_millis(500)).await;
    assert!(!run.is_finished(), "still inside the bounded close");
    assert!(!is_connected(), "not ready while closing a stalled socket");
    let exit = tokio::time::timeout(Duration::from_secs(5), run)
        .await
        .expect("close is bounded")
        .expect("join");
    assert!(matches!(exit, SocketExit::Stalled { .. }), "{exit:?}");
    drop(server);

    // 5. An authenticated active socket that stalls clears readiness.
    let (client, mut server) = pair().await;
    let (tx, _events) = mpsc::unbounded_channel();
    let (status_tx, mut status) = watch::channel(LinkStatus::Connecting);
    let deadline = tokio::time::Instant::now() + HANDSHAKE_TIMEOUT;
    let run = tokio::spawn(async move {
        let mut cursors = HashMap::new();
        let mut authed_at = None;
        drive_connection(
            client,
            &tx,
            SocketRole::Active,
            &mut cursors,
            &mut authed_at,
            deadline,
            &status_tx,
        )
        .await
    });
    server.send(authen_ok()).await.expect("send authen");
    status
        .wait_for(|s| *s == LinkStatus::Online)
        .await
        .expect("online");
    assert!(is_connected());
    let keep = tokio::spawn(async move { while server.next().await.is_some() {} });
    let exit = tokio::time::timeout(STALL_TIMEOUT + Duration::from_secs(5), run)
        .await
        .expect("stall detected")
        .expect("join");
    keep.abort();
    assert!(matches!(exit, SocketExit::Stalled { .. }), "{exit:?}");
    assert!(
        !is_connected(),
        "a stalled socket must not report connected"
    );
}
