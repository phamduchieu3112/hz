//! Attachment downloads through the real coordinator (`download::download` /
//! `download::transfer`) with a scripted in-memory server on a paused clock. No network.
//!
//! Covers: no total deadline, idle bound on headers and body, cancel while waiting for
//! headers, while reading, between retries and right before publishing, task abort, `.part`
//! and final-name collisions, safe resume only with a strong ETag and `If-Range`, malformed,
//! short or changed ranges, length checks, disk failures, retry exhaustion, the account check,
//! cancel on every account change, the registry, redacted errors and the notice text.

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll};
use std::time::Duration;

use futures_util::stream;
use tokio::sync::watch;
use zalo_rust::download::{
    check_resume, download, parse_content_range, progress_text, range_header, reserve,
    session_still_owns, short_name, strong_etag, transfer, Body, Chunk, ContentRange,
    DownloadError, DownloadOrigin, Fetch, FetchFuture, Head, Registry, Reply, Resume, IDLE_TIMEOUT,
    MAX_RESUMES, NOTICE_NAME_CHARS, PROGRESS_STEP,
};

/// One step of a scripted body.
#[derive(Clone)]
enum Step {
    Data(Vec<u8>),
    Fail(&'static str),
    Wait(Duration),
    Stall,
}

/// One scripted answer to a request.
enum Answer {
    Reply(Head, Vec<Step>),
    Error(&'static str),
    Hang,
}

fn body(steps: Vec<Step>) -> Body {
    Box::pin(stream::unfold(
        VecDeque::from(steps),
        |mut steps| async move {
            loop {
                match steps.pop_front()? {
                    Step::Data(bytes) => return Some((Ok(Chunk::new(bytes)), steps)),
                    Step::Fail(e) => return Some((Err(e.to_string()), steps)),
                    Step::Wait(d) => tokio::time::sleep(d).await,
                    Step::Stall => std::future::pending::<()>().await,
                }
            }
        },
    ))
}

/// A server that plays `answers` in order and records every request.
struct FakeServer {
    answers: VecDeque<Answer>,
    seen: Arc<Mutex<Vec<Option<Resume>>>>,
}

impl FakeServer {
    fn new(answers: Vec<Answer>) -> (Self, Arc<Mutex<Vec<Option<Resume>>>>) {
        let seen = Arc::new(Mutex::new(Vec::new()));
        (
            Self {
                answers: answers.into(),
                seen: seen.clone(),
            },
            seen,
        )
    }
}

impl Fetch for FakeServer {
    fn fetch(&mut self, resume: Option<Resume>) -> FetchFuture<'_> {
        self.seen.lock().expect("seen").push(resume);
        let answer = self.answers.pop_front().unwrap_or(Answer::Hang);
        Box::pin(async move {
            match answer {
                Answer::Reply(head, steps) => Ok(Reply {
                    head,
                    body: body(steps),
                }),
                Answer::Error(e) => Err(e.to_string()),
                Answer::Hang => std::future::pending().await,
            }
        })
    }
}

const ETAG: &str = "\"v1\"";

fn full(len: u64, ranges: bool, etag: Option<&str>) -> Head {
    Head {
        status: 200,
        content_length: Some(len),
        accept_ranges: ranges.then(|| "bytes".to_string()),
        etag: etag.map(str::to_string),
        content_range: None,
    }
}

fn partial(from: u64, total: u64, etag: Option<&str>) -> Head {
    Head {
        status: 206,
        content_length: Some(total - from),
        accept_ranges: Some("bytes".into()),
        etag: etag.map(str::to_string),
        content_range: Some(format!("bytes {from}-{}/{total}", total - 1)),
    }
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("zalo-dl-{tag}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).expect("temp dir");
    d
}

fn listing(d: &Path) -> Vec<String> {
    let mut names: Vec<String> = std::fs::read_dir(d)
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}

async fn run(
    server: &mut FakeServer,
    d: &Path,
    cancel: &mut watch::Receiver<bool>,
) -> Result<(String, PathBuf), DownloadError> {
    download(
        server,
        d.to_path_buf(),
        "report.pdf".into(),
        cancel,
        &mut |_, _| {},
    )
    .await
}

#[test]
fn constants_match_the_plan() {
    assert_eq!(IDLE_TIMEOUT, Duration::from_secs(30));
    assert_eq!(MAX_RESUMES, 3);
    assert_eq!(range_header(300), "bytes=300-");
}

#[tokio::test(start_paused = true)]
async fn a_slow_download_longer_than_the_old_total_limit_completes() {
    let d = dir("slow");
    let steps = (0..4u8)
        .flat_map(|i| {
            [
                Step::Wait(Duration::from_secs(20)),
                Step::Data(vec![b'a' + i; 100_000]),
            ]
        })
        .collect();
    let (mut server, _) = FakeServer::new(vec![Answer::Reply(full(400_000, false, None), steps)]);
    let (_tx, mut cancel) = watch::channel(false);
    let mut seen = Vec::new();
    let started = tokio::time::Instant::now();
    let (name, path) = download(
        &mut server,
        d.clone(),
        "report.pdf".into(),
        &mut cancel,
        &mut |n, t| seen.push((n, t)),
    )
    .await
    .expect("slow but steady data completes");
    assert!(
        started.elapsed() >= Duration::from_secs(80),
        "longer than 35 s in total"
    );
    assert_eq!(name, "report.pdf");
    let bytes = std::fs::read(&path).expect("final file");
    assert_eq!(bytes.len(), 400_000);
    assert_eq!((bytes[0], bytes[399_999]), (b'a', b'd'));
    assert_eq!(
        listing(&d),
        vec!["report.pdf"],
        "the .part became the final file"
    );
    assert_eq!(seen.last(), Some(&(400_000, Some(400_000))));
    assert!(
        seen.windows(2)
            .all(|w| w[1].0 - w[0].0 >= PROGRESS_STEP || w[1].0 == 400_000),
        "{seen:?}"
    );
}

#[tokio::test(start_paused = true)]
async fn response_headers_that_never_come_stop_after_the_idle_limit() {
    let d = dir("headers");
    let (mut server, seen) = FakeServer::new(vec![Answer::Hang]);
    let (_tx, mut cancel) = watch::channel(false);
    let started = tokio::time::Instant::now();
    let err = run(&mut server, &d, &mut cancel)
        .await
        .expect_err("stalled headers");
    assert_eq!(err, DownloadError::Idle);
    let waited = started.elapsed();
    assert!(
        waited >= IDLE_TIMEOUT && waited < IDLE_TIMEOUT + Duration::from_secs(1),
        "{waited:?}"
    );
    assert!(err.to_string().contains("30 giây"), "{err}");
    assert_eq!(seen.lock().expect("seen").len(), 1);
    assert!(listing(&d).is_empty(), "nothing reserved before headers");
}

#[tokio::test(start_paused = true)]
async fn cancel_ends_the_wait_for_headers_at_once() {
    let d = dir("cancel-headers");
    let (mut server, _) = FakeServer::new(vec![Answer::Hang]);
    let (tx, mut cancel) = watch::channel(false);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let _ = tx.send(true);
        tokio::time::sleep(Duration::from_secs(600)).await;
    });
    let started = tokio::time::Instant::now();
    let err = run(&mut server, &d, &mut cancel)
        .await
        .expect_err("cancelled");
    assert_eq!(err, DownloadError::Cancelled);
    assert!(
        started.elapsed() < Duration::from_secs(6),
        "{:?}",
        started.elapsed()
    );
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_stalled_body_without_resume_support_is_an_error_and_leaves_nothing() {
    let d = dir("idle");
    let (mut server, seen) = FakeServer::new(vec![Answer::Reply(
        full(1000, false, None),
        vec![Step::Data(vec![1; 10]), Step::Stall],
    )]);
    let (_tx, mut cancel) = watch::channel(false);
    let err = run(&mut server, &d, &mut cancel).await.expect_err("stall");
    assert_eq!(err, DownloadError::Idle);
    assert_eq!(
        seen.lock().expect("seen").len(),
        1,
        "no Accept-Ranges: no resume"
    );
    assert!(listing(&d).is_empty(), "both reserved files removed");
}

#[tokio::test(start_paused = true)]
async fn cancel_while_reading_stops_at_once_and_leaves_nothing() {
    let d = dir("cancel-body");
    let steps = vec![
        Step::Data(vec![1; 10]),
        Step::Wait(Duration::from_secs(20)),
        Step::Data(vec![2; 10]),
    ];
    let (mut server, _) = FakeServer::new(vec![Answer::Reply(full(20, true, Some(ETAG)), steps)]);
    let (tx, mut cancel) = watch::channel(false);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let _ = tx.send(true);
        tokio::time::sleep(Duration::from_secs(600)).await;
    });
    let started = tokio::time::Instant::now();
    let err = run(&mut server, &d, &mut cancel)
        .await
        .expect_err("cancelled");
    assert_eq!(err, DownloadError::Cancelled);
    assert!(!err.is_transient());
    assert!(started.elapsed() < Duration::from_secs(6));
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_broken_stream_resumes_with_range_and_if_range() {
    let d = dir("resume");
    let (mut server, seen) = FakeServer::new(vec![
        Answer::Reply(
            full(500, true, Some(ETAG)),
            vec![Step::Data(vec![b'x'; 300]), Step::Fail("connection reset")],
        ),
        Answer::Reply(
            partial(300, 500, Some(ETAG)),
            vec![Step::Data(vec![b'y'; 200])],
        ),
    ]);
    let (_tx, mut cancel) = watch::channel(false);
    let (_, path) = run(&mut server, &d, &mut cancel).await.expect("resumed");
    let bytes = std::fs::read(&path).expect("final");
    assert_eq!(&bytes[..300], &[b'x'; 300][..]);
    assert_eq!(&bytes[300..], &[b'y'; 200][..]);
    assert_eq!(
        *seen.lock().expect("seen"),
        vec![
            None,
            Some(Resume {
                from: 300,
                etag: ETAG.into()
            })
        ],
        "the resume request carries the received length and the strong tag"
    );
    assert_eq!(listing(&d), vec!["report.pdf"]);
}

#[tokio::test(start_paused = true)]
async fn without_a_strong_etag_a_broken_download_is_never_resumed() {
    for etag in [None, Some("W/\"v1\""), Some("v1")] {
        let d = dir("no-etag");
        let (mut server, seen) = FakeServer::new(vec![
            Answer::Reply(
                full(500, true, etag),
                vec![Step::Data(vec![1; 300]), Step::Fail("reset")],
            ),
            Answer::Reply(partial(300, 500, etag), vec![Step::Data(vec![2; 200])]),
        ]);
        let (_tx, mut cancel) = watch::channel(false);
        let err = run(&mut server, &d, &mut cancel)
            .await
            .expect_err("not resumed");
        assert!(matches!(err, DownloadError::Stream(_)), "{etag:?}: {err:?}");
        assert_eq!(
            seen.lock().expect("seen").len(),
            1,
            "{etag:?}: no second request"
        );
        assert!(listing(&d).is_empty());
    }
}

async fn resume_with(answer: Head) -> (Result<(String, PathBuf), DownloadError>, Vec<String>) {
    let d = dir("resume-check");
    let (mut server, _) = FakeServer::new(vec![
        Answer::Reply(
            full(500, true, Some(ETAG)),
            vec![Step::Data(vec![1; 300]), Step::Fail("reset")],
        ),
        Answer::Reply(answer, vec![Step::Data(vec![2; 200])]),
    ]);
    let (_tx, mut cancel) = watch::channel(false);
    let res = run(&mut server, &d, &mut cancel).await;
    (res, listing(&d))
}

#[tokio::test(start_paused = true)]
async fn unsafe_resume_answers_are_refused_and_nothing_is_published() {
    let changed = partial(300, 500, Some("\"v2\""));
    let missing_tag = partial(300, 500, None);
    let full_resend = Head {
        status: 200,
        ..partial(300, 500, Some(ETAG))
    };
    let short = Head {
        content_range: Some("bytes 300-399/500".into()),
        content_length: Some(100),
        ..partial(300, 500, Some(ETAG))
    };
    let malformed = Head {
        content_range: Some("bytes 300".into()),
        ..partial(300, 500, Some(ETAG))
    };
    let other_total = Head {
        content_range: Some("bytes 300-999/1000".into()),
        content_length: Some(700),
        ..partial(300, 500, Some(ETAG))
    };
    let other_offset = Head {
        content_range: Some("bytes 0-499/500".into()),
        content_length: Some(500),
        ..partial(300, 500, Some(ETAG))
    };
    let unknown_total = Head {
        content_range: Some("bytes 300-499/*".into()),
        ..partial(300, 500, Some(ETAG))
    };
    for (what, head) in [
        ("changed tag", changed),
        ("missing tag", missing_tag),
        ("200 resend", full_resend),
        ("short range", short),
        ("malformed range", malformed),
        ("other total", other_total),
        ("other offset", other_offset),
        ("unknown total", unknown_total),
    ] {
        let (res, files) = resume_with(head).await;
        assert_eq!(res.expect_err(what), DownloadError::ResumeRefused, "{what}");
        assert!(files.is_empty(), "{what}: {files:?}");
    }
}

#[tokio::test(start_paused = true)]
async fn a_body_shorter_than_announced_is_never_published() {
    let d = dir("short");
    let (mut server, _) = FakeServer::new(vec![Answer::Reply(
        full(1000, false, None),
        vec![Step::Data(vec![1; 400])],
    )]);
    let (_tx, mut cancel) = watch::channel(false);
    let err = run(&mut server, &d, &mut cancel).await.expect_err("short");
    assert_eq!(
        err,
        DownloadError::Incomplete {
            received: 400,
            expected: 1000
        }
    );
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn a_resumed_segment_that_ends_early_is_never_published() {
    let d = dir("short-resume");
    let (mut server, _) = FakeServer::new(vec![
        Answer::Reply(
            full(1000, true, Some(ETAG)),
            vec![Step::Data(vec![1; 300]), Step::Fail("reset")],
        ),
        Answer::Reply(
            partial(300, 1000, Some(ETAG)),
            vec![Step::Data(vec![2; 100])],
        ),
    ]);
    let (_tx, mut cancel) = watch::channel(false);
    let err = run(&mut server, &d, &mut cancel).await.expect_err("short");
    assert_eq!(
        err,
        DownloadError::Incomplete {
            received: 400,
            expected: 1000
        }
    );
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn failed_and_stalled_resume_requests_give_up_after_the_limit() {
    let d = dir("exhaust");
    let (mut server, seen) = FakeServer::new(vec![
        Answer::Reply(
            full(500, true, Some(ETAG)),
            vec![Step::Data(vec![1; 300]), Step::Fail("reset")],
        ),
        Answer::Error("refused"),
        Answer::Hang,
        Answer::Error("refused again"),
        Answer::Reply(
            partial(300, 500, Some(ETAG)),
            vec![Step::Data(vec![2; 200])],
        ),
    ]);
    let (_tx, mut cancel) = watch::channel(false);
    let started = tokio::time::Instant::now();
    let err = run(&mut server, &d, &mut cancel)
        .await
        .expect_err("exhausted");
    assert!(matches!(err, DownloadError::Stream(_)), "{err:?}");
    assert_eq!(
        seen.lock().expect("seen").len(),
        1 + MAX_RESUMES as usize,
        "no fourth resume"
    );
    assert!(
        started.elapsed() >= IDLE_TIMEOUT,
        "the hung resume request waited the idle limit"
    );
    assert!(started.elapsed() < IDLE_TIMEOUT * 2);
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn cancel_during_a_hung_resume_request_stops_at_once() {
    let d = dir("cancel-retry");
    let (mut server, seen) = FakeServer::new(vec![
        Answer::Reply(
            full(500, true, Some(ETAG)),
            vec![
                Step::Data(vec![1; 300]),
                Step::Wait(Duration::from_secs(2)),
                Step::Fail("reset"),
            ],
        ),
        Answer::Hang,
    ]);
    let (tx, mut cancel) = watch::channel(false);
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_secs(5)).await;
        let _ = tx.send(true);
        tokio::time::sleep(Duration::from_secs(600)).await;
    });
    let started = tokio::time::Instant::now();
    let err = run(&mut server, &d, &mut cancel)
        .await
        .expect_err("cancelled");
    assert_eq!(err, DownloadError::Cancelled);
    assert!(started.elapsed() < Duration::from_secs(6));
    assert_eq!(seen.lock().expect("seen").len(), 2);
    assert!(listing(&d).is_empty());
}

#[tokio::test(start_paused = true)]
async fn cancel_after_the_last_byte_is_honoured_before_publishing() {
    let d = dir("cancel-final");
    let (mut server, _) = FakeServer::new(vec![Answer::Reply(
        full(10, false, None),
        vec![Step::Data(vec![1; 10])],
    )]);
    let (tx, mut cancel) = watch::channel(false);
    let err = download(
        &mut server,
        d.clone(),
        "report.pdf".into(),
        &mut cancel,
        &mut |n, _| {
            if n == 10 {
                let _ = tx.send(true);
            }
        },
    )
    .await
    .expect_err("cancelled before publish");
    assert_eq!(err, DownloadError::Cancelled);
    assert!(
        listing(&d).is_empty(),
        "no final file appears after a cancel"
    );
}

#[tokio::test(start_paused = true)]
async fn an_aborted_task_removes_its_files_and_its_registration() {
    static REGISTRY: Registry = Registry::new();
    let d = dir("abort");
    let (registration, mut cancel) = REGISTRY.register();
    let id = registration.id();
    let task_dir = d.clone();
    let task = tokio::spawn(async move {
        let _registration = registration;
        let (mut server, _) = FakeServer::new(vec![Answer::Reply(
            full(100, true, Some(ETAG)),
            vec![Step::Data(vec![1; 10]), Step::Stall],
        )]);
        run(&mut server, &task_dir, &mut cancel).await
    });
    for _ in 0..200 {
        if listing(&d).len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    assert_eq!(
        listing(&d),
        vec!["report.pdf", "report.pdf.part"],
        "transfer under way"
    );
    assert!(REGISTRY.contains(id));
    task.abort();
    assert!(task.await.expect_err("aborted").is_cancelled());
    assert!(listing(&d).is_empty(), "the guard removed both files");
    assert!(
        !REGISTRY.contains(id),
        "the registration went with the task"
    );
}

#[tokio::test(start_paused = true)]
async fn existing_files_and_part_files_are_never_overwritten_or_deleted() {
    let d = dir("collide");
    std::fs::write(d.join("report.pdf.part"), b"another download").expect("seed part");
    std::fs::write(d.join("report (1).pdf"), b"older copy").expect("seed final");
    let (mut server, _) = FakeServer::new(vec![Answer::Reply(
        full(3, false, None),
        vec![Step::Data(b"new".to_vec())],
    )]);
    let (_tx, mut cancel) = watch::channel(false);
    let (name, path) = run(&mut server, &d, &mut cancel)
        .await
        .expect("saved under a free name");
    assert_eq!(name, "report (2).pdf");
    assert_eq!(std::fs::read(&path).expect("new"), b"new");
    assert_eq!(
        std::fs::read(d.join("report.pdf.part")).expect("kept"),
        b"another download"
    );
    assert_eq!(
        std::fs::read(d.join("report (1).pdf")).expect("kept"),
        b"older copy"
    );
    assert_eq!(
        listing(&d),
        vec!["report (1).pdf", "report (2).pdf", "report.pdf.part"],
        "the probed placeholder was removed"
    );

    let (mut failing, _) = FakeServer::new(vec![Answer::Reply(
        full(100, false, None),
        vec![Step::Data(vec![1; 10]), Step::Fail("reset")],
    )]);
    run(&mut failing, &d, &mut cancel).await.expect_err("fails");
    assert_eq!(
        std::fs::read(d.join("report.pdf.part")).expect("still kept"),
        b"another download"
    );
    assert_eq!(
        listing(&d),
        vec!["report (1).pdf", "report (2).pdf", "report.pdf.part"],
        "only its own files removed"
    );
}

#[test]
fn reserve_creates_both_files_fresh_and_its_guard_removes_only_them() {
    let d = dir("reserve");
    std::fs::write(d.join("a.txt"), b"mine").expect("seed");
    let r = reserve(&d, "a.txt").expect("reserve");
    assert_eq!(r.final_name, "a (1).txt");
    assert!(r.files.final_path().exists() && r.files.part_path().exists());
    drop(r);
    assert_eq!(listing(&d), vec!["a.txt"]);
    assert!(
        reserve(&d, "../evil.txt").is_err(),
        "names stay inside the folder"
    );
}

/// A file whose writes or flushes fail.
struct BrokenDisk {
    fail_write: bool,
    fail_flush: bool,
}

impl tokio::io::AsyncWrite for BrokenDisk {
    fn poll_write(
        self: Pin<&mut Self>,
        _: &mut Context<'_>,
        buf: &[u8],
    ) -> Poll<std::io::Result<usize>> {
        if self.fail_write {
            return Poll::Ready(Err(std::io::Error::other("disk full")));
        }
        Poll::Ready(Ok(buf.len()))
    }
    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        if self.fail_flush {
            return Poll::Ready(Err(std::io::Error::other("flush failed")));
        }
        Poll::Ready(Ok(()))
    }
    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<std::io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

#[tokio::test(start_paused = true)]
async fn disk_failures_are_terminal_and_never_resumed() {
    for (fail_write, fail_flush) in [(true, false), (false, true)] {
        let (mut server, seen) = FakeServer::new(vec![Answer::Reply(
            full(500, true, Some(ETAG)),
            vec![Step::Data(vec![1; 300]), Step::Fail("reset")],
        )]);
        let first = server.answers.pop_front().map(|a| match a {
            Answer::Reply(head, steps) => Reply {
                head,
                body: body(steps),
            },
            _ => unreachable!(),
        });
        let (_tx, mut cancel) = watch::channel(false);
        let mut disk = BrokenDisk {
            fail_write,
            fail_flush,
        };
        let err = transfer(
            &mut server,
            first.expect("first"),
            &mut disk,
            &mut cancel,
            &mut |_, _| {},
        )
        .await
        .expect_err("disk error");
        assert!(
            matches!(err, DownloadError::Disk(_)),
            "write {fail_write} flush {fail_flush}: {err:?}"
        );
        assert!(!err.is_transient());
        assert!(
            seen.lock().expect("seen").is_empty(),
            "no resume request after a disk failure"
        );
    }
}

#[tokio::test(start_paused = true)]
async fn http_errors_reserve_nothing() {
    for status in [404u16, 206, 500] {
        let d = dir("http");
        let (mut server, _) = FakeServer::new(vec![Answer::Reply(
            Head {
                status,
                ..full(10, false, None)
            },
            vec![],
        )]);
        let (_tx, mut cancel) = watch::channel(false);
        assert_eq!(
            run(&mut server, &d, &mut cancel).await.expect_err("status"),
            DownloadError::Http(status)
        );
        assert!(listing(&d).is_empty());
    }
}

#[test]
fn content_range_parsing_is_complete_and_strict() {
    assert_eq!(
        parse_content_range("bytes 300-999/1000"),
        Some(ContentRange {
            start: 300,
            end: 999,
            total: Some(1000)
        })
    );
    assert_eq!(
        parse_content_range("bytes 300-999/*"),
        Some(ContentRange {
            start: 300,
            end: 999,
            total: None
        })
    );
    for bad in [
        "bytes 300",
        "bytes 300-/1000",
        "bytes 300-999",
        "bytes 999-300/1000",
        "bytes 300-1000/1000",
        "items 0-1/2",
        "bytes -1-5/9",
        "bytes 1-2/x",
    ] {
        assert_eq!(parse_content_range(bad), None, "{bad}");
    }
    assert_eq!(strong_etag(Some(" \"abc\" ")), Some("\"abc\""));
    assert_eq!(strong_etag(Some("W/\"abc\"")), None);
    assert_eq!(
        check_resume(&partial(300, 500, Some(ETAG)), 300, ETAG, Some(500)),
        Ok(500)
    );
    assert_eq!(
        check_resume(&partial(300, 500, Some(ETAG)), 300, ETAG, None),
        Ok(500)
    );
    let wrong_len = Head {
        content_length: Some(10),
        ..partial(300, 500, Some(ETAG))
    };
    assert_eq!(
        check_resume(&wrong_len, 300, ETAG, Some(500)),
        Err(DownloadError::ResumeRefused)
    );
}

#[test]
fn a_download_runs_only_for_the_account_and_epoch_it_was_started_in() {
    let a = DownloadOrigin::new("111", 7);
    assert!(session_still_owns(&a, Some("111"), "111", 7));
    assert!(
        !session_still_owns(&a, Some("222"), "222", 8),
        "switched account"
    );
    assert!(
        !session_still_owns(&a, Some("222"), "111", 7),
        "session holds another account"
    );
    assert!(!session_still_owns(&a, None, "111", 7), "signed out");
    assert!(
        !session_still_owns(&a, Some("111"), "", 8),
        "logged out in the GUI"
    );
    assert!(
        !session_still_owns(&a, Some("111"), "111", 9),
        "same account, new epoch"
    );
    let signed_out = DownloadOrigin::new("", 7);
    assert!(
        !session_still_owns(&signed_out, Some(""), "", 7),
        "never for a signed-out origin"
    );
    assert!(a.applies_to("111", 7) && !a.applies_to("111", 8) && !a.applies_to("222", 7));
}

/// Every place the worker changes the active account (switch, logout, add account, a new
/// login, wipe) goes through `activate_account`, which cancels downloads first, so no
/// transfer keeps running on cookies of a session that was replaced.
#[test]
fn every_account_change_in_the_worker_cancels_downloads() {
    let worker = std::fs::read_to_string("src/gui/worker.rs")
        .expect("worker")
        .replace("\r\n", "\n");
    let helper = worker
        .find("fn activate_account(uin: &str) {")
        .expect("activate_account");
    let body = &worker[helper..helper + worker[helper..].find("\n}\n").expect("end")];
    let cancel = body.find("DOWNLOADS.cancel_all();").expect("cancel first");
    let set = body
        .find("crate::account_manager::set_active_uin(uin);")
        .expect("then switch");
    assert!(
        cancel < set,
        "downloads are cancelled before the account changes"
    );
    assert_eq!(
        worker.matches("set_active_uin(").count(),
        1,
        "only activate_account may call set_active_uin directly"
    );
    assert!(
        worker.matches("activate_account(").count() >= 8,
        "switch, logout, QR, logins and wipe"
    );
}

/// The worker hands the transfer to the coordinator and never back to the single 35 s
/// request it used to make.
#[test]
fn the_worker_downloads_through_the_coordinator() {
    let worker = std::fs::read_to_string("src/gui/worker.rs")
        .expect("worker")
        .replace("\r\n", "\n");
    let start = worker
        .find("async fn download_attachment_with_original_name(")
        .expect("fn");
    let body = &worker[start..start + worker[start..].find("\n}\n").expect("end")];
    assert!(body.contains("crate::download::download("), "{body}");
    assert!(
        !body.contains(".send()"),
        "no direct request in the attachment download"
    );
    assert!(
        worker.contains("s.download_client()"),
        "the client without a total deadline"
    );
    assert!(worker.contains(
        "WorkerCmd::CancelDownload { id } => {\n                            DOWNLOADS.cancel(id);"
    ));
}

#[tokio::test]
async fn the_registry_cancels_one_or_all_downloads() {
    static REGISTRY: Registry = Registry::new();
    let (first, mut rx1) = REGISTRY.register();
    let (second, mut rx2) = REGISTRY.register();
    assert_ne!(first.id(), second.id());
    REGISTRY.cancel(first.id());
    assert!(*rx1.borrow_and_update());
    assert!(!*rx2.borrow_and_update());
    REGISTRY.cancel_all();
    assert!(*rx2.borrow_and_update());
    drop(first);
    drop(second);
    assert!(REGISTRY.is_empty());
}

#[test]
fn errors_never_show_their_text_in_debug_output() {
    let err = DownloadError::Stream(
        "error sending request for url (https://f.zdn.vn/x?sig=SECRET)".into(),
    );
    let debug = format!("{err:?}");
    assert!(
        !debug.contains("SECRET") && !debug.contains("https"),
        "{debug}"
    );
    assert!(!format!("{:?}", DownloadError::Disk("C:\\Users\\me".into())).contains("Users"));
}

#[test]
fn notice_text_stays_short() {
    assert_eq!(
        progress_text("a.pdf", 1024 * 1024, Some(4 * 1024 * 1024)),
        "Đang tải \"a.pdf\" — 1,0 / 4,0 MB (25%)"
    );
    assert_eq!(
        progress_text("a.pdf", 0, None),
        "Đang tải \"a.pdf\" — 0,0 MB"
    );
    let long = format!("{}.pdf", "x".repeat(300));
    let short = short_name(&long);
    assert_eq!(short.chars().count(), NOTICE_NAME_CHARS);
    assert!(short.ends_with("xxxxxxxx.pdf") && short.contains('…'));
}

#[test]
fn each_download_notice_gets_a_bounded_row() {
    let ws = std::fs::read_to_string("src/gui/workspace.rs")
        .expect("workspace")
        .replace("\r\n", "\n");
    let block = &ws[ws.find(".id_salt(\"download_notices\")").expect("notices")..];
    let block = &block[..block.find("cancel_download = Some(*id);").expect("cancel")];
    assert!(
        block.contains("set_max_height(DOWNLOAD_NOTICE_ROW_HEIGHT)"),
        "one notice must not take the whole stack"
    );
    assert!(
        ws.contains("const DOWNLOAD_NOTICE_ROW_HEIGHT: f32 = 44.0;")
            && ws.contains("const DOWNLOAD_NOTICES_MAX_HEIGHT: f32 = 132.0;")
    );
}
