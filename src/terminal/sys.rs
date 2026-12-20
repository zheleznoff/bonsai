use std::ffi::{c_int, c_ulong, c_void};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};

static TERMINATE_REQUESTED: AtomicBool = AtomicBool::new(false);

const STDIN_FD: c_int = 0;
const STDOUT_FD: c_int = 1;
const POLLIN: i16 = 0x0001;
const SIGINT: c_int = 2;
const SIGTERM: c_int = 15;

#[cfg(any(
    target_os = "macos",
    target_os = "freebsd",
    target_os = "openbsd",
    target_os = "netbsd",
    target_os = "dragonfly"
))]
const TIOCGWINSZ: c_ulong = 0x4008_7468;

#[cfg(target_os = "linux")]
const TIOCGWINSZ: c_ulong = 0x5413;

#[repr(C)]
struct Winsize {
    ws_row: u16,
    ws_col: u16,
    ws_xpixel: u16,
    ws_ypixel: u16,
}

#[repr(C)]
struct PollFd {
    fd: c_int,
    events: i16,
    revents: i16,
}

extern "C" {
    fn isatty(fd: c_int) -> c_int;
    fn ioctl(fd: c_int, request: c_ulong, ...) -> c_int;
    fn poll(fds: *mut PollFd, nfds: c_ulong, timeout: c_int) -> c_int;
    fn read(fd: c_int, buf: *mut c_void, count: usize) -> isize;
    fn signal(sig: c_int, handler: extern "C" fn(c_int)) -> usize;
}

extern "C" fn handle_signal(_sig: c_int) {
    TERMINATE_REQUESTED.store(true, Ordering::SeqCst);
}

pub fn install_signal_handlers() {
    unsafe {
        signal(SIGINT, handle_signal);
        signal(SIGTERM, handle_signal);
    }
}

pub fn terminate_requested() -> bool {
    TERMINATE_REQUESTED.load(Ordering::SeqCst)
}

pub fn is_interactive_tty() -> bool {
    unsafe { isatty(STDIN_FD) != 0 && isatty(STDOUT_FD) != 0 }
}

pub fn read_nonblocking_stdin(buf: &mut [u8]) -> usize {
    let mut pfd = PollFd {
        fd: STDIN_FD,
        events: POLLIN,
        revents: 0,
    };

    let ready = unsafe { poll(&mut pfd, 1, 0) };
    if ready <= 0 || (pfd.revents & POLLIN) == 0 {
        return 0;
    }

    let n = unsafe { read(STDIN_FD, buf.as_mut_ptr() as *mut c_void, buf.len()) };
    if n > 0 {
        n as usize
    } else {
        0
    }
}

pub fn query_terminal_size() -> Option<(usize, usize)> {
    let mut ws = Winsize {
        ws_row: 0,
        ws_col: 0,
        ws_xpixel: 0,
        ws_ypixel: 0,
    };

    for fd in [STDOUT_FD, STDIN_FD] {
        let res = unsafe { ioctl(fd, TIOCGWINSZ, &mut ws) };
        if res == 0 && ws.ws_col > 0 && ws.ws_row > 0 {
            return Some((ws.ws_col as usize, ws.ws_row as usize));
        }
    }

    None
}

pub fn capture_stty_state() -> Option<String> {
    let output = Command::new("stty")
        .arg("-g")
        .stdin(Stdio::inherit())
        .stderr(Stdio::null())
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }

    let trimmed = String::from_utf8(output.stdout).ok()?.trim().to_string();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed)
    }
}

pub fn enable_raw_input_mode() {
    let _ = Command::new("stty")
        .args(["-icanon", "-echo", "-isig", "min", "0", "time", "0"])
        .stdin(Stdio::inherit())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn restore_stty_state(saved: &str) {
    let _ = Command::new("stty")
        .arg(saved)
        .stdin(Stdio::inherit())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}
