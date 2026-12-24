//! The WebSocket honours the account proxy. Tunnels are tested against in-memory
//! proxies (`tokio::io::duplex`); no socket is opened. A configured proxy never turns into a
//! direct connection.

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use zalo_rust::proxy_tunnel::{
    connect_authority, connect_status, first_hop, http_connect, open_tunnel, route_for,
    socks5_connect, ws_target, ProxyError, ProxyKind, ProxyTarget, Route, TargetAddr,
};
use zalo_rust::session::{normalize_proxy_url, proxied_client_builder, Session};

fn proxy(route: Route) -> ProxyTarget {
    match route {
        Route::Proxy(p) => p,
        Route::Direct => panic!("a configured proxy must not route directly"),
    }
}

#[test]
fn routes_follow_the_setting_and_never_fall_back_to_direct() {
    assert_eq!(route_for(None), Ok(Route::Direct));
    assert_eq!(route_for(Some("   ")), Ok(Route::Direct));

    let p = proxy(route_for(Some("http://user:p%40ss@10.0.0.2:3128")).expect("http"));
    assert_eq!(p.kind, ProxyKind::Http);
    assert_eq!((p.host.as_str(), p.port), ("10.0.0.2", 3128));
    assert_eq!(p.auth, Some(("user".into(), "p@ss".into())));

    let p = proxy(route_for(Some("10.0.0.3:8080")).expect("bare host:port"));
    assert_eq!((p.kind, p.port), (ProxyKind::Http, 8080));

    let p = proxy(route_for(Some("socks5://proxy.local")).expect("socks5"));
    assert_eq!(
        (p.kind, p.port),
        (ProxyKind::Socks5 { remote_dns: false }, 1080)
    );
    let p = proxy(route_for(Some("socks5h://proxy.local:9050")).expect("socks5h"));
    assert_eq!(p.kind, ProxyKind::Socks5 { remote_dns: true });

    for bad in ["https://secure.proxy:443", "ftp://x:21", "http://", "::::"] {
        assert!(
            matches!(route_for(Some(bad)), Err(ProxyError::Config(_))),
            "{bad} must be refused, not ignored"
        );
    }
}

#[test]
fn the_first_hop_is_the_proxy_whenever_one_is_set() {
    let direct = first_hop(&Route::Direct, "ws1-msg.chat.zalo.me", 443);
    assert_eq!(direct, ("ws1-msg.chat.zalo.me".to_string(), 443));
    let p = route_for(Some("socks5://10.0.0.9:1081")).expect("route");
    assert_eq!(
        first_hop(&p, "ws1-msg.chat.zalo.me", 443),
        ("10.0.0.9".to_string(), 1081)
    );
}

#[test]
fn credentials_never_show_in_debug_or_errors() {
    let r = route_for(Some("http://alice:topsecret@10.0.0.2:3128")).expect("route");
    let shown = format!("{r:?}");
    assert!(
        !shown.contains("topsecret") && !shown.contains("alice"),
        "{shown}"
    );
    let err = route_for(Some("https://alice:topsecret@x:1")).expect_err("https");
    assert!(!err.to_string().contains("topsecret"));
}

async fn read_head(s: &mut tokio::io::DuplexStream) -> String {
    let mut head = Vec::new();
    let mut b = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        s.read_exact(&mut b).await.expect("head");
        head.push(b[0]);
    }
    String::from_utf8(head).expect("utf8")
}

#[tokio::test]
async fn http_connect_tunnels_without_eating_target_bytes() {
    let (mut client, mut server) = tokio::io::duplex(4096);
    let fake = tokio::spawn(async move {
        let head = read_head(&mut server).await;
        server
            .write_all(b"HTTP/1.1 200 Connection established\r\nVia: fake\r\n\r\n")
            .await
            .expect("reply");
        let mut hello = [0u8; 5];
        server.read_exact(&mut hello).await.expect("client hello");
        assert_eq!(&hello, b"hello");
        server.write_all(b"TLS").await.expect("target bytes");
        head
    });
    let auth = ("u".to_string(), "p".to_string());
    http_connect(&mut client, "ws1-msg.chat.zalo.me", 443, Some(&auth))
        .await
        .expect("tunnel");
    client.write_all(b"hello").await.expect("hello");
    let mut first = [0u8; 3];
    client.read_exact(&mut first).await.expect("target bytes");
    assert_eq!(
        &first, b"TLS",
        "bytes after the tunnel belong to the target"
    );
    let head = fake.await.expect("join");
    assert!(
        head.starts_with("CONNECT ws1-msg.chat.zalo.me:443 HTTP/1.1\r\n"),
        "{head}"
    );
    assert!(
        head.contains("Proxy-Authorization: Basic dTpw\r\n"),
        "{head}"
    );
}

#[tokio::test]
async fn http_connect_reports_refusals() {
    for (reply, expected) in [
        (
            &b"HTTP/1.1 407 Proxy Authentication Required\r\n\r\n"[..],
            ProxyError::AuthFailed,
        ),
        (
            &b"HTTP/1.1 403 Forbidden\r\n\r\n"[..],
            ProxyError::Refused("HTTP 403".into()),
        ),
    ] {
        let (mut client, mut server) = tokio::io::duplex(4096);
        let reply = reply.to_vec();
        tokio::spawn(async move {
            let _ = read_head(&mut server).await;
            let _ = server.write_all(&reply).await;
        });
        assert_eq!(
            http_connect(&mut client, "h", 443, None).await,
            Err(expected)
        );
    }
    let (mut client, server) = tokio::io::duplex(4096);
    drop(server);
    assert!(
        http_connect(&mut client, "h", 443, None).await.is_err(),
        "a closed proxy is an error"
    );
}

#[tokio::test]
async fn socks5_with_password_and_remote_dns() {
    let (mut client, mut server) = tokio::io::duplex(4096);
    let fake = tokio::spawn(async move {
        let mut greet = [0u8; 4];
        server.read_exact(&mut greet).await.expect("greeting");
        assert_eq!(greet, [5, 2, 0, 2]);
        server.write_all(&[5, 2]).await.expect("choose password");
        let mut auth = [0u8; 1 + 1 + 5 + 1 + 6];
        server.read_exact(&mut auth).await.expect("auth");
        assert_eq!(&auth, b"\x01\x05alice\x06secret");
        server.write_all(&[1, 0]).await.expect("auth ok");
        let mut head = [0u8; 5];
        server.read_exact(&mut head).await.expect("request head");
        assert_eq!(&head[..4], &[5, 1, 0, 3]);
        let mut name = vec![0u8; usize::from(head[4]) + 2];
        server.read_exact(&mut name).await.expect("name and port");
        server
            .write_all(&[5, 0, 0, 1, 10, 0, 0, 1, 0x1f, 0x90, b'O', b'K'])
            .await
            .expect("reply");
        name
    });
    let auth = ("alice".to_string(), "secret".to_string());
    socks5_connect(
        &mut client,
        &TargetAddr::Domain("ws1-msg.chat.zalo.me".into()),
        443,
        Some(&auth),
    )
    .await
    .expect("tunnel");
    let mut ok = [0u8; 2];
    client.read_exact(&mut ok).await.expect("target bytes");
    assert_eq!(&ok, b"OK");
    let name = fake.await.expect("join");
    assert_eq!(&name[..name.len() - 2], b"ws1-msg.chat.zalo.me");
    assert_eq!(&name[name.len() - 2..], &443u16.to_be_bytes());
}

#[tokio::test]
async fn socks5_refusals_are_errors() {
    let (mut client, mut server) = tokio::io::duplex(4096);
    tokio::spawn(async move {
        let mut greet = [0u8; 3];
        let _ = server.read_exact(&mut greet).await;
        let _ = server.write_all(&[5, 0xFF]).await;
    });
    assert_eq!(
        socks5_connect(&mut client, &TargetAddr::Domain("h".into()), 443, None).await,
        Err(ProxyError::AuthFailed)
    );

    let (mut client, mut server) = tokio::io::duplex(4096);
    tokio::spawn(async move {
        let mut greet = [0u8; 3];
        let _ = server.read_exact(&mut greet).await;
        let _ = server.write_all(&[5, 0]).await;
        let mut req = [0u8; 10];
        let _ = server.read_exact(&mut req).await;
        let _ = server.write_all(&[5, 5, 0, 1, 0, 0, 0, 0, 0, 0]).await;
    });
    let ip = TargetAddr::Ip("10.1.2.3".parse().expect("ip"));
    assert!(matches!(
        socks5_connect(&mut client, &ip, 443, None).await,
        Err(ProxyError::Refused(_))
    ));
}

#[tokio::test]
async fn open_tunnel_dispatches_on_the_proxy_kind() {
    let (mut client, mut server) = tokio::io::duplex(4096);
    let _fake = tokio::spawn(async move {
        let _ = read_head(&mut server).await;
        let _ = server.write_all(b"HTTP/1.0 200 OK\r\n\r\n").await;
        server
    });
    let p = proxy(route_for(Some("http://10.0.0.2:3128")).expect("route"));
    open_tunnel(&mut client, &p, "h", 443)
        .await
        .expect("http tunnel");
}

#[test]
fn the_socket_dials_through_the_route() {
    let s = std::fs::read_to_string("src/socket.rs")
        .expect("socket")
        .replace("\r\n", "\n");
    let connect = s
        .split("async fn connect_ws(")
        .nth(1)
        .and_then(|rest| rest.split("\n}\n").next())
        .expect("connect_ws");
    assert!(
        connect.contains("crate::proxy_tunnel::route_for(sess.proxy_url.as_deref())"),
        "{connect}"
    );
    assert!(
        connect.contains("crate::proxy_tunnel::open_tunnel("),
        "{connect}"
    );
    assert!(
        connect.contains("client_async_tls_with_config("),
        "{connect}"
    );
    let direct = connect.find("Route::Direct").expect("direct arm");
    let plain = connect.find("connect_async(").expect("direct connect");
    assert!(
        direct < plain,
        "the plain connect is only for the direct route"
    );
    assert_eq!(connect.matches("connect_async(").count(), 1);
}

#[test]
fn reqwest_supports_socks_proxies() {
    let toml = std::fs::read_to_string("Cargo.toml").expect("manifest");
    let line = toml
        .lines()
        .find(|l| l.starts_with("reqwest = "))
        .expect("reqwest dependency");
    assert!(line.contains("\"socks\""), "{line}");
}

#[test]
fn temporary_account_clients_use_the_proxy() {
    assert!(zalo_rust::session::proxied_client_builder(None).is_ok());
    assert!(zalo_rust::session::proxied_client_builder(Some("socks5://10.0.0.2:1080")).is_ok());
    assert!(
        zalo_rust::session::proxied_client_builder(Some("ftp://10.0.0.2:21")).is_err(),
        "an unusable proxy is an error, not a direct client"
    );
    let body = |path: &str, start: &str| -> String {
        let s = std::fs::read_to_string(path)
            .expect("source")
            .replace("\r\n", "\n");
        let i = s.find(start).unwrap_or_else(|| panic!("missing {start}"));
        s[i..].split("\n}\n").next().unwrap_or_default().to_string()
    };
    for (path, start) in [
        ("src/chat.rs", "pub async fn scrape_opengraph_metadata("),
        (
            "src/gui/worker.rs",
            "async fn fetch_and_parse_zinstant_card(",
        ),
    ] {
        let f = body(path, start);
        assert!(
            f.contains("crate::session::proxied_client_builder("),
            "{path}: {start}"
        );
        assert!(!f.contains("reqwest::Client::builder()"), "{path}: {start}");
    }
    let ws = std::fs::read_to_string("src/gui/workspace.rs")
        .expect("workspace")
        .replace("\r\n", "\n");
    let video = ws
        .split("let target_path = temp_path;")
        .nth(1)
        .expect("video download");
    let video = &video[..video.find("std::fs::write(&target_path").expect("write")];
    assert!(video.contains("applied_proxy_blocking()"), "{video}");
    assert!(
        video.contains("proxied_client_builder(proxy.as_deref())"),
        "{video}"
    );
    assert!(
        !video.contains("settings.proxy_url"),
        "never the editable settings field: {video}"
    );
    let w = std::fs::read_to_string("src/gui/worker.rs")
        .expect("worker")
        .replace("\r\n", "\n");
    let query = w
        .split("WorkerCmd::QueryAppliedProxy { reply } => {")
        .nth(1)
        .expect("query handler");
    let query = &query[..query.find("WorkerCmd::SetProxy").expect("next arm")];
    assert!(
        query.contains(".lock().await.proxy_url.clone()"),
        "answers from the live session: {query}"
    );
}

// ---- Strict replies, IPv6, URI validation, relink, log codes ----

/// Run `http_connect` against a fake proxy that answers `reply` in one write.
async fn connect_with_reply(reply: &'static [u8]) -> Result<(), ProxyError> {
    let (mut client, mut server) = tokio::io::duplex(64 * 1024);
    let fake = tokio::spawn(async move {
        let _ = read_head(&mut server).await;
        let _ = server.write_all(reply).await;
        server
    });
    let res = http_connect(&mut client, "h", 443, None).await;
    drop(fake);
    res
}

#[test]
fn connect_status_line_is_strict() {
    assert_eq!(
        connect_status(b"HTTP/1.1 200 Connection established\r\n\r\n"),
        Ok(200)
    );
    assert_eq!(connect_status(b"HTTP/1.0 200\r\nVia: x\r\n\r\n"), Ok(200));
    for bad in [
        &b"garbage 200 OK\r\n\r\n"[..],
        b"HTTP/2 200 OK\r\n\r\n",
        b"HTTP/1.1 2000 OK\r\n\r\n",
        b"HTTP/1.1 20 OK\r\n\r\n",
        b"HTTP/1.1  200 OK\r\n\r\n",
        b"HTTP/1.1 200OK\r\n\r\n",
        b"HTTP/1.1 200 OK\r\nno-colon-header\r\n\r\n",
        b"HTTP/1.1 200 OK\nVia: x\r\n\r\n",
        b"HTTP/1.1 200 OK\r\n",
        b"\xff\xfe 200\r\n\r\n",
    ] {
        assert!(
            matches!(connect_status(bad), Err(ProxyError::Refused(_))),
            "{:?} must be refused",
            String::from_utf8_lossy(bad)
        );
    }
}

#[tokio::test]
async fn http_connect_accepts_only_a_well_formed_200() {
    assert_eq!(connect_with_reply(b"HTTP/1.1 200 OK\r\n\r\n").await, Ok(()));
    assert!(matches!(
        connect_with_reply(b"garbage 200 OK\r\n\r\n").await,
        Err(ProxyError::Refused(_))
    ));
    assert_eq!(
        connect_with_reply(b"HTTP/1.1 204 No Content\r\n\r\n").await,
        Err(ProxyError::Refused("HTTP 204".into())),
        "only 200 opens a tunnel"
    );
}

#[tokio::test]
async fn http_connect_rejects_leftover_bytes_after_the_head() {
    assert!(
        matches!(
            connect_with_reply(b"HTTP/1.1 200 OK\r\n\r\nunexpected").await,
            Err(ProxyError::Refused(_))
        ),
        "a proxy must not speak before the client's TLS hello"
    );
}

#[tokio::test]
async fn http_connect_bounds_the_response_head() {
    let (mut client, mut server) = tokio::io::duplex(64 * 1024);
    tokio::spawn(async move {
        let _ = read_head(&mut server).await;
        let mut big = b"HTTP/1.1 200 OK\r\n".to_vec();
        big.extend(vec![b'a'; 20 * 1024]);
        let _ = server.write_all(&big).await;
        tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
    });
    assert!(matches!(
        http_connect(&mut client, "h", 443, None).await,
        Err(ProxyError::Refused(_))
    ));
}

/// Fake SOCKS5 proxy without authentication: reads the greeting and a request for `req_len`
/// bytes, then writes `reply` and returns the request.
fn socks_fake(
    mut server: tokio::io::DuplexStream,
    req_len: usize,
    reply: Vec<u8>,
) -> tokio::task::JoinHandle<(Vec<u8>, tokio::io::DuplexStream)> {
    tokio::spawn(async move {
        let mut greet = [0u8; 3];
        server.read_exact(&mut greet).await.expect("greeting");
        assert_eq!(greet, [5, 1, 0]);
        server.write_all(&[5, 0]).await.expect("no auth");
        let mut req = vec![0u8; req_len];
        server.read_exact(&mut req).await.expect("request");
        server.write_all(&reply).await.expect("reply");
        (req, server)
    })
}

#[tokio::test]
async fn socks5_without_auth_and_ipv4_target() {
    let (mut client, server) = tokio::io::duplex(4096);
    let fake = socks_fake(server, 10, vec![5, 0, 0, 1, 1, 2, 3, 4, 0, 80, b'O', b'K']);
    let ip = TargetAddr::Ip("10.1.2.3".parse().expect("ip"));
    socks5_connect(&mut client, &ip, 443, None)
        .await
        .expect("tunnel");
    let mut ok = [0u8; 2];
    client.read_exact(&mut ok).await.expect("target bytes");
    assert_eq!(
        &ok, b"OK",
        "the bound address is read exactly, nothing more"
    );
    let (req, _) = fake.await.expect("join");
    assert_eq!(req, vec![5, 1, 0, 1, 10, 1, 2, 3, 1, 187]);
}

#[tokio::test]
async fn socks5_reads_an_ipv6_bound_address_exactly() {
    let (mut client, server) = tokio::io::duplex(4096);
    let mut reply = vec![5, 0, 0, 4];
    reply.extend([0u8; 16]);
    reply.extend([0, 80, b'O', b'K']);
    let _fake = socks_fake(server, 10, reply);
    let ip = TargetAddr::Ip("10.1.2.3".parse().expect("ip"));
    socks5_connect(&mut client, &ip, 443, None)
        .await
        .expect("tunnel");
    let mut ok = [0u8; 2];
    client.read_exact(&mut ok).await.expect("target bytes");
    assert_eq!(&ok, b"OK");
}

#[tokio::test]
async fn socks5_rejects_malformed_replies() {
    for reply in [
        vec![4, 0, 0, 1, 0, 0, 0, 0, 0, 0],
        vec![5, 0, 1, 1, 0, 0, 0, 0, 0, 0],
        vec![5, 0, 0, 7, 0, 0, 0, 0, 0, 0],
        vec![5, 0, 0, 3, 0, 0, 0],
        vec![5, 1, 0, 1, 0, 0, 0, 0, 0, 0],
    ] {
        let (mut client, server) = tokio::io::duplex(4096);
        let _fake = socks_fake(server, 10, reply.clone());
        let ip = TargetAddr::Ip("10.1.2.3".parse().expect("ip"));
        assert!(
            matches!(
                socks5_connect(&mut client, &ip, 443, None).await,
                Err(ProxyError::Refused(_))
            ),
            "{reply:?} must be refused"
        );
    }
}

#[tokio::test]
async fn socks5_auth_reply_must_be_rfc1929() {
    for (status, expected_auth_failed) in [([0u8, 0u8], false), ([5, 0], false), ([1, 1], true)] {
        let (mut client, mut server) = tokio::io::duplex(4096);
        tokio::spawn(async move {
            let mut greet = [0u8; 4];
            let _ = server.read_exact(&mut greet).await;
            let _ = server.write_all(&[5, 2]).await;
            let mut auth = [0u8; 5];
            let _ = server.read_exact(&mut auth).await;
            let _ = server.write_all(&status).await;
            tokio::time::sleep(std::time::Duration::from_secs(3600)).await;
        });
        let auth = ("u".to_string(), "p".to_string());
        let res = socks5_connect(
            &mut client,
            &TargetAddr::Domain("h".into()),
            443,
            Some(&auth),
        )
        .await;
        if expected_auth_failed {
            assert_eq!(res, Err(ProxyError::AuthFailed));
        } else {
            assert!(
                matches!(res, Err(ProxyError::Refused(_))),
                "{status:?}: {res:?}"
            );
        }
    }
}

#[test]
fn ipv6_targets_are_bracketed_exactly_once() {
    assert_eq!(connect_authority("2001:db8::1", 443), "[2001:db8::1]:443");
    assert_eq!(connect_authority("[2001:db8::1]", 443), "[2001:db8::1]:443");
    assert_eq!(
        connect_authority("ws1-msg.chat.zalo.me", 443),
        "ws1-msg.chat.zalo.me:443"
    );
    assert_eq!(
        ws_target("wss://[2001:db8::1]:8443/?zpw_ver=1"),
        Some(("2001:db8::1".to_string(), 8443))
    );
    assert_eq!(
        ws_target("wss://ws1-msg.chat.zalo.me/x"),
        Some(("ws1-msg.chat.zalo.me".to_string(), 443))
    );
    let p = proxy(route_for(Some("socks5://[::1]:1081")).expect("ipv6 proxy"));
    assert_eq!(
        (p.host.as_str(), p.port),
        ("::1", 1081),
        "the first hop gets a bare IPv6 host"
    );
}

#[tokio::test]
async fn http_tunnel_to_an_ipv6_target() {
    let (mut client, mut server) = tokio::io::duplex(4096);
    let fake = tokio::spawn(async move {
        let head = read_head(&mut server).await;
        let _ = server.write_all(b"HTTP/1.1 200 OK\r\n\r\n").await;
        (head, server)
    });
    let p = proxy(route_for(Some("http://10.0.0.2:3128")).expect("route"));
    open_tunnel(&mut client, &p, "[2001:db8::1]", 443)
        .await
        .expect("tunnel");
    let (head, _server) = fake.await.expect("join");
    assert!(
        head.starts_with("CONNECT [2001:db8::1]:443 HTTP/1.1\r\nHost: [2001:db8::1]:443\r\n"),
        "{head}"
    );
}

#[tokio::test]
async fn socks_tunnel_to_an_ipv6_target_uses_atyp_4() {
    for url in ["socks5h://10.0.0.2:1080", "socks5://10.0.0.2:1080"] {
        let (mut client, server) = tokio::io::duplex(4096);
        let fake = socks_fake(server, 4 + 16 + 2, vec![5, 0, 0, 1, 0, 0, 0, 0, 0, 0]);
        let p = proxy(route_for(Some(url)).expect("route"));
        open_tunnel(&mut client, &p, "[2001:db8::1]", 443)
            .await
            .expect("tunnel");
        let (req, _) = fake.await.expect("join");
        let ip: std::net::Ipv6Addr = "2001:db8::1".parse().expect("ip");
        assert_eq!(&req[..4], &[5, 1, 0, 4], "{url}");
        assert_eq!(&req[4..20], &ip.octets(), "{url}");
        assert_eq!(&req[20..], &443u16.to_be_bytes(), "{url}");
    }
}

#[test]
fn proxy_uris_reqwest_would_drop_are_refused() {
    for bad in [
        "socks5h://bad%20host:1080",
        "socks5://bad%20host:1080",
        "socks5://bad host:1080",
        "http://10.0.0.2:3128/path",
        "http://10.0.0.2:3128/?q=1",
        "http://10.0.0.2:3128/#frag",
        "socks4://10.0.0.2:1080",
    ] {
        assert!(normalize_proxy_url(bad).is_err(), "{bad} must be refused");
        assert!(
            proxied_client_builder(Some(bad)).is_err(),
            "{bad}: no silent direct client"
        );
        assert!(
            matches!(route_for(Some(bad)), Err(ProxyError::Config(_))),
            "{bad}"
        );
        let mut s = Session::new(false, false, false).expect("session");
        assert!(s.set_proxy(Some(bad)).is_err(), "{bad}");
        assert_eq!(s.proxy_url, None, "{bad}: a refused proxy is not applied");
    }
    let ok = |raw: &str| normalize_proxy_url(raw).expect("valid").expect("some");
    assert_eq!(
        ok("socks5://proxy.local"),
        "socks5://proxy.local:1080",
        "SOCKS port explicit"
    );
    assert_eq!(ok("socks5h://10.0.0.2"), "socks5h://10.0.0.2:1080");
    assert_eq!(ok("10.0.0.3:8080"), "http://10.0.0.3:8080");
    assert_eq!(
        ok("http://user:p%40ss@10.0.0.2:3128"),
        "http://user:p%40ss@10.0.0.2:3128"
    );
    assert_eq!(ok("http://[::1]:3128"), "http://[::1]:3128");
    assert_eq!(
        ok("https://secure.proxy:8443/"),
        "https://secure.proxy:8443"
    );
    let mut s = Session::new(false, false, false).expect("session");
    assert_eq!(
        s.set_proxy(Some("socks5://proxy.local")).expect("valid"),
        Some("socks5://proxy.local:1080".to_string())
    );
}

#[test]
fn revoking_the_owner_stops_the_old_socket_from_registering() {
    let owner = zalo_rust::socket::reserve_active_owner();
    zalo_rust::socket::revoke_active_owner();
    let (tx, _rx) = tokio::sync::mpsc::unbounded_channel();
    assert!(zalo_rust::socket::register_active_connection_for(owner, tx).is_none());
}

#[test]
fn set_proxy_relinks_the_socket() {
    let w = std::fs::read_to_string("src/gui/worker.rs")
        .expect("worker")
        .replace("\r\n", "\n");
    let set = w
        .split("WorkerCmd::SetProxy { proxy_url } => {")
        .nth(1)
        .and_then(|r| r.split("GuiEvent::ProxyUpdated(res)").next())
        .expect("SetProxy handler");
    let apply = set.find(".set_proxy(Some(&proxy_url))").expect("apply");
    let revoke = set
        .find("crate::socket::revoke_active_owner();")
        .expect("revoke on change");
    assert!(apply < revoke, "{set}");
    assert!(set.contains("s.proxy_url != before"), "{set}");
}

#[test]
fn proxy_log_lines_use_fixed_english_codes() {
    let errors = [
        ProxyError::Config("Cấu hình http://alice:secret@10.0.0.2".into()),
        ProxyError::Refused("x".into()),
        ProxyError::AuthFailed,
        ProxyError::Io("y".into()),
    ];
    let codes: Vec<_> = errors.iter().map(ProxyError::code).collect();
    assert_eq!(
        codes,
        [
            "proxy_config",
            "proxy_refused",
            "proxy_auth_failed",
            "proxy_io"
        ]
    );
    let s = std::fs::read_to_string("src/socket.rs")
        .expect("socket")
        .replace("\r\n", "\n");
    let connect = s.split("async fn connect_ws(").nth(1).expect("connect_ws");
    let connect = &connect[..connect.find("\n}\n").expect("end")];
    for line in connect
        .lines()
        .filter(|l| l.contains("log_sync(") || l.contains("Transport(format!(\"proxy"))
    {
        assert!(line.contains("e.code()"), "{line}");
        assert!(!line.contains("{e}"), "{line}");
    }
}

#[test]
fn restoring_an_unusable_saved_proxy_blocks_instead_of_going_direct() {
    let bad = "socks5h://bad%20host:1080";
    let mut s = Session::new(false, false, false).expect("session");
    assert!(
        s.restore_proxy(bad).is_err(),
        "the caller is told, to warn the user"
    );
    assert!(
        s.proxy_blocked(),
        "an unusable saved proxy blocks the account"
    );
    assert_eq!(
        s.proxy_url.as_deref(),
        Some(bad),
        "the raw value is kept, not cleared to direct"
    );
    assert!(
        matches!(
            route_for(s.proxy_url.as_deref()),
            Err(ProxyError::Config(_))
        ),
        "the websocket must not route directly"
    );
    assert!(
        proxied_client_builder(s.proxy_url.as_deref()).is_err(),
        "no direct temporary client"
    );

    s.set_proxy(Some(""))
        .expect("clearing explicitly is allowed");
    assert!(!s.proxy_blocked());
    assert_eq!(route_for(s.proxy_url.as_deref()), Ok(Route::Direct));

    let mut s = Session::new(false, false, false).expect("session");
    s.restore_proxy("socks5://proxy.local")
        .expect("a valid proxy restores");
    assert!(!s.proxy_blocked());
    assert_eq!(s.proxy_url.as_deref(), Some("socks5://proxy.local:1080"));
}

#[test]
fn startup_and_saved_session_restore_use_the_fail_closed_path() {
    let gui = std::fs::read_to_string("src/gui.rs")
        .expect("gui")
        .replace("\r\n", "\n");
    assert!(gui.contains("session.restore_proxy(&loaded_settings.proxy_url)"));
    assert!(!gui.contains("session.set_proxy(Some(&loaded_settings.proxy_url))"));
    assert!(gui.contains("if session.proxy_blocked() {"));
    let session = std::fs::read_to_string("src/session.rs")
        .expect("session")
        .replace("\r\n", "\n");
    assert!(
        session.contains("if self.restore_proxy(p).is_err() {"),
        "saved sessions restore fail-closed"
    );
}
