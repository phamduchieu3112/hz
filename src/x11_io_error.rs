//! Exit at once when the connection to the X server is lost.
//!
//! Xlib calls its I/O error handler when the X server goes away (logout, an Xwayland or Xorg
//! restart). The default handler calls `exit(1)`, and `exit` runs the thread-local destructors of
//! the GUI thread. eframe keeps winit's event loop in a thread-local, so dropping it calls
//! `XDestroyIC` on the dead display. When an XIM server such as ibus-x11 owns that input context,
//! `XDestroyIC` waits for a reply in `_XReadEvents` that never comes and spins on a full CPU core
//! forever. The hung process still holds the single-instance lock, so every later launch only
//! asks it to show its window and quits: the app cannot be opened again until it is killed.
//!
//! The handler installed here ends the process with `_exit(1)` instead. It skips only what `exit`
//! would have run at that point: thread-local destructors and C `atexit` handlers. Neither path
//! runs the app's own shutdown (`on_exit`), so no data that a lost X connection used to save is
//! lost now.

use std::os::raw::c_int;
use x11_dl::xlib::{Display, Xlib};

/// Line written to stderr (the journal) before exiting.
const LOST_CONNECTION_LOG: &[u8] = b"hz: lost the connection to the X server, exiting\n";

/// Uses only `write(2)` and `_exit(2)`: other threads may hold Rust's stderr lock or the
/// allocator lock when Xlib calls this.
extern "C" fn exit_on_io_error(_display: *mut Display) -> c_int {
    unsafe {
        libc::write(
            libc::STDERR_FILENO,
            LOST_CONNECTION_LOG.as_ptr().cast(),
            LOST_CONNECTION_LOG.len(),
        );
        libc::_exit(1)
    }
}

/// Install the handler for the whole process. Call before eframe opens its display.
///
/// Opens `libX11.so.6`, the same library winit loads, so both share one handler table (x11-dl
/// never unloads it). Returns `false` when libX11 is not installed; then winit cannot use X11
/// either and there is nothing to guard.
pub fn install() -> bool {
    let Ok(xlib) = Xlib::open() else {
        return false;
    };
    unsafe { (xlib.XSetIOErrorHandler)(Some(exit_on_io_error)) };
    true
}
