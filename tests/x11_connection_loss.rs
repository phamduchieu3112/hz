//! The GUI must exit, not hang, when the X server goes away (see `src/x11_io_error.rs`).
#![cfg(target_os = "linux")]

use std::io::Read;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use x11_dl::xlib::Xlib;

#[test]
fn install_replaces_the_default_io_error_handler() {
    let Ok(xlib) = Xlib::open() else {
        eprintln!("libX11 is not installed, nothing to check");
        return;
    };
    assert!(zalo_rust::x11_io_error::install());
    // Setting `None` restores Xlib's default and returns the handler that was active.
    let ours = unsafe { (xlib.XSetIOErrorHandler)(None) };
    let default = unsafe { (xlib.XSetIOErrorHandler)(ours) };
    let ours = ours.map(|f| f as usize);
    assert!(ours.is_some(), "no I/O error handler installed");
    assert_ne!(
        ours,
        default.map(|f| f as usize),
        "still Xlib's default handler, which exit()s and hangs in XDestroyIC"
    );
}

/// Runs the real GUI on a private Xvfb with ibus-x11 as XIM server, kills the X server and
/// checks the process ends. With Xlib's default handler it spun forever inside `XDestroyIC`.
#[test]
#[ignore = "needs Xvfb, xprop, xwininfo, ibus-daemon and dbus-run-session"]
fn gui_exits_when_the_x_server_dies_with_an_xim_server() {
    let tools = [
        "Xvfb",
        "xprop",
        "xwininfo",
        "ibus-daemon",
        "dbus-run-session",
    ];
    for tool in tools {
        let found = Command::new("sh")
            .args(["-c", &format!("command -v {tool}")])
            .stdout(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        assert!(found, "{tool} is required for this test");
    }
    let work = std::env::temp_dir().join(format!("hz-x11-loss-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&work);
    for sub in ["home", "data", "config", "run"] {
        std::fs::create_dir_all(work.join(sub)).expect("create test dirs");
    }
    std::fs::set_permissions(
        work.join("run"),
        std::os::unix::fs::PermissionsExt::from_mode(0o700),
    )
    .expect("chmod runtime dir");

    let mut child = Command::new("dbus-run-session")
        .args(["--", "bash", "-c", SCENARIO, "scenario"])
        .arg(env!("CARGO_BIN_EXE_hz"))
        .arg(&work)
        .env_clear()
        .env("PATH", std::env::var_os("PATH").unwrap_or_default())
        .env("LANG", "C.UTF-8")
        .env("HOME", work.join("home"))
        .env("XDG_CONFIG_HOME", work.join("config"))
        .env("XDG_RUNTIME_DIR", work.join("run"))
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .expect("start dbus-run-session");
    let deadline = Instant::now() + Duration::from_secs(180);
    while child.try_wait().expect("poll scenario").is_none() {
        assert!(Instant::now() < deadline, "scenario did not finish");
        std::thread::sleep(Duration::from_millis(200));
    }
    let mut out = String::new();
    child
        .stdout
        .take()
        .expect("scenario stdout")
        .read_to_string(&mut out)
        .expect("read scenario output");
    let app_log = std::fs::read_to_string(work.join("app.log")).unwrap_or_default();
    let _ = std::fs::remove_dir_all(&work);
    assert!(
        out.contains("RESULT exited"),
        "GUI did not exit after the X server died. Xlib's default I/O error handler calls exit(), \
         whose thread-local destructors hang in XDestroyIC: install \
         zalo_rust::x11_io_error before eframe opens the display.\n--- scenario\n{out}\n\
         --- app log\n{app_log}"
    );
}

/// `$1` = hz binary, `$2` = scratch dir. Prints `RESULT exited` or `RESULT hung`.
const SCENARIO: &str = r#"
set -u
bin=$1 w=$2
Xvfb -displayfd 3 -nolisten tcp -screen 0 1280x800x24 3>"$w/display" 2>"$w/xvfb.log" &
xvfb=$!
for _ in $(seq 100); do [ -s "$w/display" ] && break; sleep 0.1; done
export DISPLAY=:$(head -1 "$w/display")
ibus-daemon --xim --panel=disable --replace >"$w/ibus.log" 2>&1 &
for _ in $(seq 100); do xprop -root XIM_SERVERS 2>/dev/null | grep -q ibus && break; sleep 0.2; done
xprop -root XIM_SERVERS | grep -q ibus || { echo "SETUP ibus-x11 did not register"; kill $xvfb; exit 1; }
export XMODIFIERS=@im=ibus
"$bin" --gui --data-dir "$w/data" >"$w/app.log" 2>&1 &
app=$!
for _ in $(seq 120); do xwininfo -root -tree 2>/dev/null | grep -q '"Gia Lô"' && break; sleep 0.5; done
xwininfo -root -tree | grep -q '"Gia Lô"' || { echo "SETUP no hz window"; kill $app $xvfb; exit 1; }
sleep 2
kill -KILL $xvfb
for i in $(seq 20); do
  sleep 0.5
  kill -0 $app 2>/dev/null || { echo "RESULT exited"; break; }
done
if kill -0 $app 2>/dev/null; then echo "RESULT hung"; kill -KILL $app; fi
ibus exit >/dev/null 2>&1
exit 0
"#;
