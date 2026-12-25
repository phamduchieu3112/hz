//! Attachment download coordinator.
//!
//! The session's HTTP client bounds every request at 35 s in total, which fails any large
//! file on a slow line. Downloads instead bound each wait: no response headers and no byte
//! for [`IDLE_TIMEOUT`] is an error, however long the whole transfer takes. Every wait also
//! ends at once when the transfer's cancel switch turns on.
//!
//! Files: the final name and `<name>.part` are both created with `create_new`, so an existing
//! file is never truncated, and a [`TransferFiles`] guard removes exactly those two files
//! unless the transfer published. The guard lives inside the transfer future, so a dropped
//! or aborted task cleans up too.
//!
//! Resume: only when the first answer advertised `Accept-Ranges: bytes` and carried a strong
//! `ETag`. The resume request sends `Range` and `If-Range` with that tag, and the answer must
//! be `206` with the same tag and a full `Content-Range` that starts at the received length
//! and runs to the end of the same total. The published file must have the announced length.
//!
//! The network is behind the [`Fetch`] trait and the file behind `AsyncWrite`, so tests drive
//! the whole coordinator with in-memory fakes on a paused clock.

use std::future::Future;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use futures_util::{Stream, StreamExt};
use tokio::io::{AsyncWrite, AsyncWriteExt};
use tokio::sync::watch;

/// Longest wait for response headers or the next chunk of a download.
pub const IDLE_TIMEOUT: Duration = Duration::from_secs(30);
/// How many resume requests one download may send.
pub const MAX_RESUMES: u32 = 3;
/// Progress is reported at most once per this many bytes.
pub const PROGRESS_STEP: u64 = 256 * 1024;
/// Candidate names tried before giving up on a unique file name.
const MAX_NAME_ATTEMPTS: u32 = 10_000;

/// Why a download stopped. Display text is Vietnamese (shown to the user). The strings it
/// carries never contain a URL (the network adapter strips them).
#[derive(Clone, PartialEq, Eq)]
pub enum DownloadError {
    /// No headers or data for [`IDLE_TIMEOUT`].
    Idle,
    /// The user cancelled, or the account changed.
    Cancelled,
    /// The request or the connection failed.
    Stream(String),
    /// The server answered the first request with this non-success status.
    Http(u16),
    /// Writing the file failed.
    Disk(String),
    /// The body ended with another length than the server announced.
    Incomplete { received: u64, expected: u64 },
    /// The server could not continue the broken transfer safely.
    ResumeRefused,
}

impl std::fmt::Debug for DownloadError {
    /// Category only, so a log or panic message never carries server text.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::Idle => f.write_str("Idle"),
            DownloadError::Cancelled => f.write_str("Cancelled"),
            DownloadError::Stream(_) => f.write_str("Stream(..)"),
            DownloadError::Http(code) => write!(f, "Http({code})"),
            DownloadError::Disk(_) => f.write_str("Disk(..)"),
            DownloadError::Incomplete { received, expected } => {
                write!(
                    f,
                    "Incomplete {{ received: {received}, expected: {expected} }}"
                )
            }
            DownloadError::ResumeRefused => f.write_str("ResumeRefused"),
        }
    }
}

impl std::fmt::Display for DownloadError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            DownloadError::Idle => write!(
                f,
                "Không nhận được dữ liệu trong {} giây, đã dừng tải.",
                IDLE_TIMEOUT.as_secs()
            ),
            DownloadError::Cancelled => f.write_str("Đã hủy tải tập tin."),
            DownloadError::Stream(e) => write!(f, "Lỗi kết nối khi tải tập tin: {e}"),
            DownloadError::Http(code) => write!(f, "Máy chủ trả về mã HTTP {code}"),
            DownloadError::Disk(e) => write!(f, "Không thể ghi tập tin: {e}"),
            DownloadError::Incomplete { received, expected } => write!(
                f,
                "Tập tin tải về chưa đủ ({received}/{expected} byte), đã hủy."
            ),
            DownloadError::ResumeRefused => {
                f.write_str("Máy chủ không cho tải tiếp phần còn lại, vui lòng tải lại.")
            }
        }
    }
}

impl DownloadError {
    /// Whether another request may help.
    pub fn is_transient(&self) -> bool {
        matches!(self, DownloadError::Idle | DownloadError::Stream(_))
    }
}

fn disk(e: std::io::Error) -> DownloadError {
    DownloadError::Disk(e.kind().to_string())
}

/// One piece of a response body, whatever buffer type the network layer uses.
pub struct Chunk(Box<dyn AsRef<[u8]> + Send>);

impl Chunk {
    pub fn new(bytes: impl AsRef<[u8]> + Send + 'static) -> Self {
        Self(Box::new(bytes))
    }
}

impl AsRef<[u8]> for Chunk {
    fn as_ref(&self) -> &[u8] {
        (*self.0).as_ref()
    }
}
/// A response body; errors are already free of URLs.
pub type Body = Pin<Box<dyn Stream<Item = Result<Chunk, String>> + Send>>;
/// The future of one request; resolves when the response headers arrived.
pub type FetchFuture<'a> = Pin<Box<dyn Future<Output = Result<Reply, String>> + Send + 'a>>;

/// Response headers the coordinator reads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Head {
    pub status: u16,
    pub content_length: Option<u64>,
    pub accept_ranges: Option<String>,
    pub etag: Option<String>,
    pub content_range: Option<String>,
}

/// A response: headers and the body still to read.
pub struct Reply {
    pub head: Head,
    pub body: Body,
}

/// A resume request: `Range: bytes=<from>-` and `If-Range: <etag>`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resume {
    pub from: u64,
    pub etag: String,
}

/// Sends the download's requests. `None` asks for the whole file.
pub trait Fetch: Send {
    fn fetch(&mut self, resume: Option<Resume>) -> FetchFuture<'_>;
}

/// Path of the partial file for `final_path` (`report.pdf` → `report.pdf.part`).
pub fn part_path(final_path: &Path) -> PathBuf {
    let mut name = final_path
        .file_name()
        .map(|n| n.to_os_string())
        .unwrap_or_default();
    name.push(".part");
    final_path.with_file_name(name)
}

/// Resolves once `cancel` turns true; never when its sender is gone.
pub async fn cancelled(cancel: &mut watch::Receiver<bool>) {
    if cancel.wait_for(|c| *c).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/// The two files one transfer created. Dropping the guard removes both, unless
/// [`TransferFiles::publish`] succeeded. It never touches a file it did not create.
#[derive(Debug)]
pub struct TransferFiles {
    final_path: PathBuf,
    part_path: PathBuf,
    armed: bool,
}

impl TransferFiles {
    pub fn final_path(&self) -> &Path {
        &self.final_path
    }

    pub fn part_path(&self) -> &Path {
        &self.part_path
    }

    /// Move the partial file onto the reserved final name. On failure the guard stays armed,
    /// so dropping it still removes both files. Synchronous on purpose: a dropped future can
    /// never race the guard's cleanup against a rename still running elsewhere.
    pub fn publish(mut self) -> Result<PathBuf, DownloadError> {
        std::fs::rename(&self.part_path, &self.final_path).map_err(disk)?;
        self.armed = false;
        Ok(self.final_path.clone())
    }
}

impl Drop for TransferFiles {
    fn drop(&mut self) {
        if self.armed {
            let _ = std::fs::remove_file(&self.part_path);
            let _ = std::fs::remove_file(&self.final_path);
        }
    }
}

/// A unique final name and its partial file, both freshly created.
#[derive(Debug)]
pub struct Reservation {
    pub files: TransferFiles,
    pub final_name: String,
    pub part: std::fs::File,
}

fn candidate_name(name: &str, idx: u32) -> String {
    if idx == 0 {
        return name.to_string();
    }
    match name.rfind('.') {
        Some(dot) if dot > 0 && dot + 1 < name.len() => {
            format!("{} ({idx}).{}", &name[..dot], &name[dot + 1..])
        }
        _ => format!("{name} ({idx})"),
    }
}

fn create_new(path: &Path) -> std::io::Result<std::fs::File> {
    std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
}

/// Create `<dir>/<name>` (or `name (1).ext`, …) and its `.part` file, both with
/// `create_new`. A taken final name or a taken `.part` moves on to the next candidate; an
/// existing file is never opened for writing. Blocking: run it on a blocking thread.
pub fn reserve(dir: &Path, name: &str) -> Result<Reservation, DownloadError> {
    crate::storage_manager::validate_atomic_file_name(name).map_err(DownloadError::Disk)?;
    std::fs::create_dir_all(dir).map_err(disk)?;
    for idx in 0..=MAX_NAME_ATTEMPTS {
        let final_name = candidate_name(name, idx);
        let final_path = dir.join(&final_name);
        match create_new(&final_path) {
            Ok(_) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(disk(e)),
        }
        let part = part_path(&final_path);
        match create_new(&part) {
            Ok(file) => {
                return Ok(Reservation {
                    files: TransferFiles {
                        final_path,
                        part_path: part,
                        armed: true,
                    },
                    final_name,
                    part: file,
                });
            }
            Err(e) => {
                let _ = std::fs::remove_file(&final_path);
                if e.kind() != std::io::ErrorKind::AlreadyExists {
                    return Err(disk(e));
                }
            }
        }
    }
    Err(DownloadError::Disk("no unique file name".into()))
}

/// Cancel switches of the downloads in flight, by id.
pub struct Registry {
    live: Mutex<std::collections::BTreeMap<u64, watch::Sender<bool>>>,
    next: AtomicU64,
}

impl Default for Registry {
    fn default() -> Self {
        Self::new()
    }
}

impl std::fmt::Debug for Registry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Registry")
            .field("live", &self.len())
            .finish()
    }
}

impl Registry {
    pub const fn new() -> Self {
        Self {
            live: Mutex::new(std::collections::BTreeMap::new()),
            next: AtomicU64::new(1),
        }
    }

    fn with<R>(
        &self,
        f: impl FnOnce(&mut std::collections::BTreeMap<u64, watch::Sender<bool>>) -> R,
    ) -> R {
        match self.live.lock() {
            Ok(mut g) => f(&mut g),
            Err(poisoned) => f(&mut poisoned.into_inner()),
        }
    }

    /// Add a download; the returned guard removes it again when dropped.
    pub fn register(&'static self) -> (Registration, watch::Receiver<bool>) {
        let id = self.next.fetch_add(1, Ordering::Relaxed);
        let (tx, rx) = watch::channel(false);
        self.with(|m| m.insert(id, tx));
        (Registration { id, registry: self }, rx)
    }

    /// Cancel download `id` if it is still running.
    pub fn cancel(&self, id: u64) {
        self.with(|m| {
            if let Some(tx) = m.get(&id) {
                let _ = tx.send(true);
            }
        });
    }

    /// Cancel every download in flight (account switch, logout, add account).
    pub fn cancel_all(&self) {
        self.with(|m| {
            for tx in m.values() {
                let _ = tx.send(true);
            }
        });
    }

    pub fn contains(&self, id: u64) -> bool {
        self.with(|m| m.contains_key(&id))
    }

    pub fn len(&self) -> usize {
        self.with(|m| m.len())
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// One registered download; removed from its registry on drop, also when the task is
/// aborted.
#[derive(Debug)]
pub struct Registration {
    id: u64,
    registry: &'static Registry,
}

impl Registration {
    pub fn id(&self) -> u64 {
        self.id
    }
}

impl Drop for Registration {
    fn drop(&mut self) {
        let id = self.id;
        self.registry.with(|m| m.remove(&id));
    }
}

/// Whether `Accept-Ranges` lists `bytes`.
pub fn accepts_byte_ranges(accept_ranges: Option<&str>) -> bool {
    accept_ranges
        .map(|v| v.split(',').any(|t| t.trim().eq_ignore_ascii_case("bytes")))
        .unwrap_or(false)
}

/// The tag when `etag` is a strong entity tag (`"…"`, not `W/"…"`).
pub fn strong_etag(etag: Option<&str>) -> Option<&str> {
    let tag = etag?.trim();
    (tag.len() >= 2 && tag.starts_with('"') && tag.ends_with('"')).then_some(tag)
}

/// The `Range` header value that resumes after `received` bytes.
pub fn range_header(received: u64) -> String {
    format!("bytes={received}-")
}

/// A parsed `Content-Range: bytes <start>-<end>/<total>` (`total` is `None` for `*`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentRange {
    pub start: u64,
    pub end: u64,
    pub total: Option<u64>,
}

/// Parse a complete byte `Content-Range`; anything malformed is `None`.
pub fn parse_content_range(value: &str) -> Option<ContentRange> {
    let (unit, spec) = value.trim().split_once(' ')?;
    if !unit.eq_ignore_ascii_case("bytes") {
        return None;
    }
    let (range, total) = spec.trim().split_once('/')?;
    let (start, end) = range.split_once('-')?;
    let number = |s: &str| {
        let s = s.trim();
        if s.is_empty() || !s.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        s.parse::<u64>().ok()
    };
    let start = number(start)?;
    let end = number(end)?;
    let total = match total.trim() {
        "*" => None,
        t => Some(number(t)?),
    };
    if end < start || total.is_some_and(|t| end >= t) {
        return None;
    }
    Some(ContentRange { start, end, total })
}

/// Check a resume answer: `206`, the same strong tag, a `Content-Range` from exactly
/// `received` to the last byte of a known total that agrees with `expected_total`, and a
/// `Content-Length` (when sent) equal to that span. Returns the total.
pub fn check_resume(
    head: &Head,
    received: u64,
    etag: &str,
    expected_total: Option<u64>,
) -> Result<u64, DownloadError> {
    if head.status != 206 || head.etag.as_deref().map(str::trim) != Some(etag) {
        return Err(DownloadError::ResumeRefused);
    }
    let range = head
        .content_range
        .as_deref()
        .and_then(parse_content_range)
        .ok_or(DownloadError::ResumeRefused)?;
    let Some(total) = range.total else {
        return Err(DownloadError::ResumeRefused);
    };
    let span = range.end - range.start + 1;
    if range.start != received
        || range.end + 1 != total
        || expected_total.is_some_and(|t| t != total)
        || head.content_length.is_some_and(|len| len != span)
    {
        return Err(DownloadError::ResumeRefused);
    }
    Ok(total)
}

/// Send one request and wait for its headers at most [`IDLE_TIMEOUT`]; cancel ends the wait.
pub async fn request<F: Fetch + ?Sized>(
    fetch: &mut F,
    resume: Option<Resume>,
    cancel: &mut watch::Receiver<bool>,
) -> Result<Reply, DownloadError> {
    if *cancel.borrow() {
        return Err(DownloadError::Cancelled);
    }
    tokio::select! {
        biased;
        _ = cancelled(cancel) => Err(DownloadError::Cancelled),
        r = tokio::time::timeout(IDLE_TIMEOUT, fetch.fetch(resume)) => match r {
            Err(_) => Err(DownloadError::Idle),
            Ok(Err(e)) => Err(DownloadError::Stream(e)),
            Ok(Ok(reply)) => Ok(reply),
        },
    }
}

/// Append `stream` to `file`, adding each chunk to `received` only once it was written.
/// Each read waits at most `idle`; `cancel` turning true stops at once.
/// `on_progress(received)` runs whenever another [`PROGRESS_STEP`] bytes arrived and at the
/// end, after a successful flush.
pub async fn pump<S, B, E, W>(
    mut stream: S,
    file: &mut W,
    received: &mut u64,
    idle: Duration,
    cancel: &mut watch::Receiver<bool>,
    on_progress: &mut (dyn FnMut(u64) + Send),
) -> Result<(), DownloadError>
where
    S: Stream<Item = Result<B, E>> + Unpin,
    B: AsRef<[u8]>,
    E: std::fmt::Display,
    W: AsyncWrite + Unpin + ?Sized,
{
    let mut reported = *received / PROGRESS_STEP;
    loop {
        if *cancel.borrow() {
            return Err(DownloadError::Cancelled);
        }
        let next = tokio::select! {
            biased;
            _ = cancelled(cancel) => return Err(DownloadError::Cancelled),
            r = tokio::time::timeout(idle, stream.next()) => r,
        };
        match next {
            Err(_) => return Err(DownloadError::Idle),
            Ok(None) => break,
            Ok(Some(Err(e))) => return Err(DownloadError::Stream(e.to_string())),
            Ok(Some(Ok(chunk))) => {
                let bytes = chunk.as_ref();
                file.write_all(bytes).await.map_err(disk)?;
                *received = received.saturating_add(bytes.len() as u64);
                if *received / PROGRESS_STEP > reported {
                    reported = *received / PROGRESS_STEP;
                    on_progress(*received);
                }
            }
        }
    }
    file.flush().await.map_err(disk)?;
    on_progress(*received);
    Ok(())
}

/// Copy the body of `first` into `file`, resuming broken reads when that is safe (see the
/// module docs). Returns the number of bytes written; it equals the announced total when one
/// was announced. `on_progress(received, total)` reports progress.
pub async fn transfer<F, W>(
    fetch: &mut F,
    first: Reply,
    file: &mut W,
    cancel: &mut watch::Receiver<bool>,
    on_progress: &mut (dyn FnMut(u64, Option<u64>) + Send),
) -> Result<u64, DownloadError>
where
    F: Fetch + ?Sized,
    W: AsyncWrite + Unpin + ?Sized,
{
    let mut total = first.head.content_length;
    let validator = strong_etag(first.head.etag.as_deref())
        .filter(|_| accepts_byte_ranges(first.head.accept_ranges.as_deref()))
        .map(str::to_owned);
    let mut body = first.body;
    let mut received = 0u64;
    let mut resumes = 0u32;
    loop {
        let known = total;
        let mut report = |n: u64| on_progress(n, known);
        match pump(
            &mut body,
            file,
            &mut received,
            IDLE_TIMEOUT,
            cancel,
            &mut report,
        )
        .await
        {
            Ok(()) => break,
            Err(e) if !e.is_transient() => return Err(e),
            Err(e) => {
                file.flush().await.map_err(disk)?;
                let Some(etag) = validator.as_deref().filter(|_| received > 0) else {
                    return Err(e);
                };
                let mut last = e;
                body = loop {
                    if resumes >= MAX_RESUMES {
                        return Err(last);
                    }
                    if *cancel.borrow() {
                        return Err(DownloadError::Cancelled);
                    }
                    resumes += 1;
                    let resume = Resume {
                        from: received,
                        etag: etag.to_owned(),
                    };
                    match request(fetch, Some(resume), cancel).await {
                        Ok(reply) => {
                            total = Some(check_resume(&reply.head, received, etag, total)?);
                            crate::logger::log_sync(&format!(
                                "download resumed at byte {received} (attempt {resumes})"
                            ));
                            break reply.body;
                        }
                        Err(err) if err.is_transient() => last = err,
                        Err(err) => return Err(err),
                    }
                };
            }
        }
    }
    if let Some(expected) = total {
        if received != expected {
            return Err(DownloadError::Incomplete { received, expected });
        }
    }
    Ok(received)
}

/// Download one file into `dir` under `name` (or the next free `name (n).ext`): request,
/// reserve both files, transfer, then publish unless cancelled meanwhile. Returns the final
/// name and path. Every failure, cancel or drop of this future removes the files it created.
pub async fn download<F: Fetch + ?Sized>(
    fetch: &mut F,
    dir: PathBuf,
    name: String,
    cancel: &mut watch::Receiver<bool>,
    on_progress: &mut (dyn FnMut(u64, Option<u64>) + Send),
) -> Result<(String, PathBuf), DownloadError> {
    let first = request(fetch, None, cancel).await?;
    let status = first.head.status;
    if !(200..300).contains(&status) || status == 206 {
        return Err(DownloadError::Http(status));
    }
    let reservation = tokio::task::spawn_blocking(move || reserve(&dir, &name))
        .await
        .map_err(|_| DownloadError::Disk("reserve task failed".into()))??;
    let Reservation {
        files,
        final_name,
        part,
    } = reservation;
    let mut part = tokio::fs::File::from_std(part);
    transfer(fetch, first, &mut part, cancel, on_progress).await?;
    drop(part);
    if *cancel.borrow() {
        return Err(DownloadError::Cancelled);
    }
    let path = files.publish()?;
    Ok((final_name, path))
}

/// Longest file name a progress notice shows before eliding the middle, so one notice stays
/// one short row.
pub const NOTICE_NAME_CHARS: usize = 48;

/// `name` cut to [`NOTICE_NAME_CHARS`] characters, keeping its start and its extension end.
pub fn short_name(name: &str) -> String {
    let count = name.chars().count();
    if count <= NOTICE_NAME_CHARS {
        return name.to_string();
    }
    let tail = 12;
    let head = NOTICE_NAME_CHARS - tail - 1;
    let start: String = name.chars().take(head).collect();
    let end: String = name.chars().skip(count - tail).collect();
    format!("{start}…{end}")
}

/// "Đang tải \"report.pdf\" — 1,2 / 4,0 MB (30%)" for the download notice.
pub fn progress_text(name: &str, received: u64, total: Option<u64>) -> String {
    let mb = |b: u64| format!("{:.1}", b as f64 / (1024.0 * 1024.0)).replace('.', ",");
    let name = short_name(name);
    match total.filter(|t| *t > 0) {
        Some(t) => format!(
            "Đang tải \"{name}\" — {} / {} MB ({}%)",
            mb(received),
            mb(t),
            (received.saturating_mul(100) / t).min(100)
        ),
        None => format!("Đang tải \"{name}\" — {} MB", mb(received)),
    }
}

/// The account a download was started for: the GUI's active uin and account epoch
/// ([`crate::account_manager::account_epoch`]) when the user clicked.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DownloadOrigin {
    pub uin: String,
    pub epoch: u64,
}

impl DownloadOrigin {
    pub fn new(uin: impl Into<String>, epoch: u64) -> Self {
        Self {
            uin: uin.into(),
            epoch,
        }
    }

    /// Whether this download belongs to account `uin` in account epoch `epoch` (a switch,
    /// logout or new login bumps the epoch). Never true for a signed-out origin.
    pub fn applies_to(&self, uin: &str, epoch: u64) -> bool {
        !self.uin.is_empty() && self.uin == uin && self.epoch == epoch
    }
}

/// Whether a download started for `origin` may use the live session: the session is logged
/// in as that account and the account is still the active one in the same epoch. A relogin
/// that replaces the session cancels every download in flight before this check can see it.
pub fn session_still_owns(
    origin: &DownloadOrigin,
    session_uin: Option<&str>,
    active_uin: &str,
    active_epoch: u64,
) -> bool {
    origin.applies_to(active_uin, active_epoch) && session_uin == Some(origin.uin.as_str())
}
