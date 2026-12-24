//! Proxy tunnels for the `zpw_ws` WebSocket.
//!
//! `reqwest` already honours the account proxy for HTTP; the WebSocket opens its own TCP
//! connection, so it needs the tunnel set up here: an HTTP `CONNECT` or a SOCKS5 `CONNECT`
//! over any byte stream, then TLS and the WebSocket upgrade on top. The handshakes take an
//! `AsyncRead + AsyncWrite` so tests drive them with an in-memory proxy.
//!
//! With a proxy configured, [`route_for`] never answers "direct": a proxy that cannot be used
//! is an error, and the caller retries through the proxy instead of leaking the real address.

use base64::Engine;
use tokio::io::{AsyncRead, AsyncReadExt, AsyncWrite, AsyncWriteExt};

/// Longest HTTP `CONNECT` response head accepted from a proxy.
const MAX_CONNECT_RESPONSE: usize = 8 * 1024;

/// How a connection reaches the Zalo server.
#[derive(Clone, PartialEq, Eq)]
pub enum Route {
    Direct,
    Proxy(ProxyTarget),
}

/// Kind of proxy server.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProxyKind {
    /// HTTP proxy reached in clear text, tunnelling with `CONNECT`.
    Http,
    /// SOCKS5; `remote_dns` (`socks5h://`) lets the proxy resolve the host name.
    Socks5 { remote_dns: bool },
}

/// A proxy server and its optional credentials.
#[derive(Clone, PartialEq, Eq)]
pub struct ProxyTarget {
    pub kind: ProxyKind,
    pub host: String,
    pub port: u16,
    pub auth: Option<(String, String)>,
}

impl std::fmt::Debug for ProxyTarget {
    /// Never prints the credentials.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ProxyTarget")
            .field("kind", &self.kind)
            .field("host", &self.host)
            .field("port", &self.port)
            .field("auth", &self.auth.is_some())
            .finish()
    }
}

impl std::fmt::Debug for Route {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Route::Direct => f.write_str("Direct"),
            Route::Proxy(p) => f.debug_tuple("Proxy").field(p).finish(),
        }
    }
}

/// Why a proxy could not be used. Display text is Vietnamese (shown to the user) and never
/// contains credentials.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProxyError {
    /// The configured proxy URL cannot be used for the socket.
    Config(String),
    /// The proxy refused the tunnel or broke the protocol.
    Refused(String),
    /// The proxy asked for credentials that were missing or wrong.
    AuthFailed,
    /// Reading from or writing to the proxy failed.
    Io(String),
}

impl std::fmt::Display for ProxyError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ProxyError::Config(why) => write!(f, "Cấu hình proxy không dùng được: {why}"),
            ProxyError::Refused(why) => write!(f, "Proxy từ chối kết nối: {why}"),
            ProxyError::AuthFailed => f.write_str("Proxy từ chối tên đăng nhập hoặc mật khẩu"),
            ProxyError::Io(why) => write!(f, "Lỗi khi nói chuyện với proxy: {why}"),
        }
    }
}

impl std::error::Error for ProxyError {}

impl ProxyError {
    /// Fixed English code for log lines: never the proxy address, credentials or the
    /// Vietnamese detail.
    pub fn code(&self) -> &'static str {
        match self {
            ProxyError::Config(_) => "proxy_config",
            ProxyError::Refused(_) => "proxy_refused",
            ProxyError::AuthFailed => "proxy_auth_failed",
            ProxyError::Io(_) => "proxy_io",
        }
    }
}

fn io_err(e: std::io::Error) -> ProxyError {
    ProxyError::Io(e.kind().to_string())
}

/// A host as written in a URL, without the brackets of an IPv6 literal.
fn bare_host(host: &str) -> &str {
    host.strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host)
}

/// The route for an account whose proxy setting is `proxy_url`. Empty means direct; anything
/// else is a proxy or an error, never a silent fallback to a direct connection.
pub fn route_for(proxy_url: Option<&str>) -> Result<Route, ProxyError> {
    let Some(raw) = proxy_url.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(Route::Direct);
    };
    let normalized = crate::session::normalize_proxy_url(raw)
        .map_err(|e| ProxyError::Config(e.to_string()))?
        .ok_or_else(|| ProxyError::Config("địa chỉ trống".into()))?;
    let url = reqwest::Url::parse(&normalized).map_err(|e| ProxyError::Config(e.to_string()))?;
    let kind = match url.scheme() {
        "http" => ProxyKind::Http,
        "socks5" => ProxyKind::Socks5 { remote_dns: false },
        "socks5h" => ProxyKind::Socks5 { remote_dns: true },
        "https" => return Err(ProxyError::Config(
            "kết nối thời gian thực chưa hỗ trợ proxy https://, hãy dùng http:// hoặc socks5://"
                .into(),
        )),
        other => {
            return Err(ProxyError::Config(format!(
                "giao thức {other}:// không được hỗ trợ"
            )))
        }
    };
    let host = url
        .host_str()
        .map(|h| bare_host(h).to_string())
        .filter(|h| !h.is_empty())
        .ok_or_else(|| ProxyError::Config("thiếu địa chỉ máy chủ proxy".into()))?;
    let port = url.port().unwrap_or(match kind {
        ProxyKind::Http => 80,
        ProxyKind::Socks5 { .. } => 1080,
    });
    let auth = (!url.username().is_empty()).then(|| {
        (
            percent_decode(url.username()),
            percent_decode(url.password().unwrap_or("")),
        )
    });
    Ok(Route::Proxy(ProxyTarget {
        kind,
        host,
        port,
        auth,
    }))
}

/// Host (IPv6 literals without brackets) and port of a `ws://` or `wss://` URL.
pub fn ws_target(url: &str) -> Option<(String, u16)> {
    let url = reqwest::Url::parse(url).ok()?;
    let host = bare_host(url.host_str()?).to_string();
    if host.is_empty() {
        return None;
    }
    Some((host, url.port_or_known_default()?))
}

fn percent_decode(s: &str) -> String {
    let bytes = s.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%' && i + 2 < bytes.len() {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("");
            if let Ok(v) = u8::from_str_radix(hex, 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Open a tunnel to `host:port` through `proxy` over `stream`, which is already connected to
/// the proxy server. On success the stream carries the target's bytes. `host` may be an IPv6
/// literal with or without brackets.
pub async fn open_tunnel<S>(
    stream: &mut S,
    proxy: &ProxyTarget,
    host: &str,
    port: u16,
) -> Result<(), ProxyError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let host = bare_host(host);
    match proxy.kind {
        ProxyKind::Http => http_connect(stream, host, port, proxy.auth.as_ref()).await,
        ProxyKind::Socks5 { remote_dns } => {
            let addr = match host.parse::<std::net::IpAddr>() {
                Ok(ip) => TargetAddr::Ip(ip),
                Err(_) if remote_dns => TargetAddr::Domain(host.to_string()),
                Err(_) => resolve_locally(host, port).await?,
            };
            socks5_connect(stream, &addr, port, proxy.auth.as_ref()).await
        }
    }
}

/// Destination address sent to a SOCKS5 proxy.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetAddr {
    Ip(std::net::IpAddr),
    Domain(String),
}

async fn resolve_locally(host: &str, port: u16) -> Result<TargetAddr, ProxyError> {
    let mut addrs = tokio::net::lookup_host((host, port))
        .await
        .map_err(io_err)?;
    addrs
        .next()
        .map(|a| TargetAddr::Ip(a.ip()))
        .ok_or_else(|| ProxyError::Io("không phân giải được tên miền đích".into()))
}

/// `host:port` for an HTTP request target; IPv6 literals are bracketed exactly once.
pub fn connect_authority(host: &str, port: u16) -> String {
    let host = bare_host(host);
    if host.parse::<std::net::Ipv6Addr>().is_ok() {
        format!("[{host}]:{port}")
    } else {
        format!("{host}:{port}")
    }
}

/// Status code of a complete `CONNECT` response head (ending in an empty line). Only an
/// `HTTP/1.0` or `HTTP/1.1` status line with a three-digit code and well-formed header lines
/// are accepted.
pub fn connect_status(head: &[u8]) -> Result<u16, ProxyError> {
    let invalid = || ProxyError::Refused("phản hồi CONNECT không hợp lệ".into());
    let text = std::str::from_utf8(head).map_err(|_| invalid())?;
    let body = text.strip_suffix("\r\n\r\n").ok_or_else(invalid)?;
    let mut lines = body.split("\r\n");
    let status = lines.next().ok_or_else(invalid)?;
    if lines
        .clone()
        .chain(std::iter::once(status))
        .any(|l| l.contains(['\r', '\n']))
    {
        return Err(invalid());
    }
    if lines.any(|l| l.is_empty() || !l.contains(':')) {
        return Err(invalid());
    }
    let rest = status
        .strip_prefix("HTTP/1.1 ")
        .or_else(|| status.strip_prefix("HTTP/1.0 "))
        .ok_or_else(invalid)?;
    let digits = rest.get(..3).ok_or_else(invalid)?;
    let after = &rest[3..];
    if !digits.bytes().all(|b| b.is_ascii_digit()) || !(after.is_empty() || after.starts_with(' '))
    {
        return Err(invalid());
    }
    digits.parse::<u16>().map_err(|_| invalid())
}

/// HTTP `CONNECT host:port`, with Basic credentials when given. Succeeds only on `200`.
/// The answer is read byte by byte (bounded) so nothing after its header is consumed, and a
/// proxy that sends bytes before the client spoke (TLS starts with the client) is refused.
pub async fn http_connect<S>(
    stream: &mut S,
    host: &str,
    port: u16,
    auth: Option<&(String, String)>,
) -> Result<(), ProxyError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let authority = connect_authority(host, port);
    let mut req = format!("CONNECT {authority} HTTP/1.1\r\nHost: {authority}\r\n");
    if let Some((user, pass)) = auth {
        let token = base64::engine::general_purpose::STANDARD.encode(format!("{user}:{pass}"));
        req.push_str(&format!("Proxy-Authorization: Basic {token}\r\n"));
    }
    req.push_str("\r\n");
    stream.write_all(req.as_bytes()).await.map_err(io_err)?;
    stream.flush().await.map_err(io_err)?;

    let mut head = Vec::with_capacity(256);
    let mut byte = [0u8; 1];
    while !head.ends_with(b"\r\n\r\n") {
        if head.len() >= MAX_CONNECT_RESPONSE {
            return Err(ProxyError::Refused("phản hồi CONNECT quá dài".into()));
        }
        let n = stream.read(&mut byte).await.map_err(io_err)?;
        if n == 0 {
            return Err(ProxyError::Refused(
                "proxy đóng kết nối trước khi trả lời".into(),
            ));
        }
        head.push(byte[0]);
    }
    match connect_status(&head)? {
        200 => {}
        407 => return Err(ProxyError::AuthFailed),
        other => return Err(ProxyError::Refused(format!("HTTP {other}"))),
    }
    let mut probe = [0u8; 1];
    match futures_util::FutureExt::now_or_never(stream.read(&mut probe)) {
        None => Ok(()),
        Some(Ok(0)) => Err(ProxyError::Refused(
            "proxy đóng đường hầm ngay khi mở".into(),
        )),
        Some(Ok(_)) => Err(ProxyError::Refused(
            "proxy gửi dữ liệu thừa sau phản hồi CONNECT".into(),
        )),
        Some(Err(e)) => Err(io_err(e)),
    }
}

/// SOCKS5 `CONNECT` (RFC 1928) with optional username/password authentication (RFC 1929).
/// Every reply field is checked and the bound address is read exactly.
pub async fn socks5_connect<S>(
    stream: &mut S,
    target: &TargetAddr,
    port: u16,
    auth: Option<&(String, String)>,
) -> Result<(), ProxyError>
where
    S: AsyncRead + AsyncWrite + Unpin,
{
    let invalid = || ProxyError::Refused("phản hồi SOCKS5 không hợp lệ".into());
    let greeting: &[u8] = if auth.is_some() {
        &[5, 2, 0, 2]
    } else {
        &[5, 1, 0]
    };
    stream.write_all(greeting).await.map_err(io_err)?;
    stream.flush().await.map_err(io_err)?;
    let mut choice = [0u8; 2];
    stream.read_exact(&mut choice).await.map_err(io_err)?;
    if choice[0] != 5 {
        return Err(ProxyError::Refused("máy chủ không phải SOCKS5".into()));
    }
    match (choice[1], auth) {
        (0, _) => {}
        (2, Some((user, pass))) => {
            let (Ok(ulen), Ok(plen)) = (u8::try_from(user.len()), u8::try_from(pass.len())) else {
                return Err(ProxyError::Config(
                    "tên đăng nhập hoặc mật khẩu proxy quá dài".into(),
                ));
            };
            let mut msg = Vec::with_capacity(3 + user.len() + pass.len());
            msg.push(1);
            msg.push(ulen);
            msg.extend_from_slice(user.as_bytes());
            msg.push(plen);
            msg.extend_from_slice(pass.as_bytes());
            stream.write_all(&msg).await.map_err(io_err)?;
            stream.flush().await.map_err(io_err)?;
            let mut status = [0u8; 2];
            stream.read_exact(&mut status).await.map_err(io_err)?;
            if status[0] != 1 {
                return Err(invalid());
            }
            if status[1] != 0 {
                return Err(ProxyError::AuthFailed);
            }
        }
        (0xFF, _) | (2, None) => return Err(ProxyError::AuthFailed),
        (other, _) => {
            return Err(ProxyError::Refused(format!(
                "phương thức xác thực {other} không hỗ trợ"
            )))
        }
    }

    let mut req = vec![5, 1, 0];
    match target {
        TargetAddr::Ip(std::net::IpAddr::V4(ip)) => {
            req.push(1);
            req.extend_from_slice(&ip.octets());
        }
        TargetAddr::Ip(std::net::IpAddr::V6(ip)) => {
            req.push(4);
            req.extend_from_slice(&ip.octets());
        }
        TargetAddr::Domain(name) => {
            let Ok(len) = u8::try_from(name.len()) else {
                return Err(ProxyError::Config("tên miền đích không hợp lệ".into()));
            };
            if len == 0 {
                return Err(ProxyError::Config("tên miền đích không hợp lệ".into()));
            }
            req.push(3);
            req.push(len);
            req.extend_from_slice(name.as_bytes());
        }
    }
    req.extend_from_slice(&port.to_be_bytes());
    stream.write_all(&req).await.map_err(io_err)?;
    stream.flush().await.map_err(io_err)?;

    let mut reply = [0u8; 4];
    stream.read_exact(&mut reply).await.map_err(io_err)?;
    if reply[0] != 5 {
        return Err(invalid());
    }
    if reply[1] != 0 {
        return Err(ProxyError::Refused(format!("SOCKS5 mã lỗi {}", reply[1])));
    }
    if reply[2] != 0 {
        return Err(invalid());
    }
    let addr_len = match reply[3] {
        1 => 4,
        4 => 16,
        3 => {
            let mut len = [0u8; 1];
            stream.read_exact(&mut len).await.map_err(io_err)?;
            if len[0] == 0 {
                return Err(invalid());
            }
            usize::from(len[0])
        }
        _ => return Err(invalid()),
    };
    let mut bound = vec![0u8; addr_len + 2];
    stream.read_exact(&mut bound).await.map_err(io_err)?;
    Ok(())
}

/// Host and port the first TCP connection goes to: the proxy when one is set, otherwise the
/// target itself.
pub fn first_hop(route: &Route, host: &str, port: u16) -> (String, u16) {
    match route {
        Route::Direct => (host.to_string(), port),
        Route::Proxy(p) => (p.host.clone(), p.port),
    }
}
