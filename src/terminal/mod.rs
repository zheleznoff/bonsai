mod awake;
mod input;
mod sys;

use std::io::{self, Write};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;

pub use awake::KeepAwakeGuard;
pub use input::InputEvent;

static SAVED_STTY: Mutex<Option<String>> = Mutex::new(None);
static IN_ALT_SCREEN: AtomicBool = AtomicBool::new(false);

pub struct TerminalGuard {
    is_tty: bool,
}

impl TerminalGuard {
    pub fn enter() -> io::Result<Self> {
        let is_tty = sys::is_interactive_tty();
        sys::install_signal_handlers();

        if is_tty {
            if let Some(state) = sys::capture_stty_state() {
                if let Ok(mut guard) = SAVED_STTY.lock() {
                    *guard = Some(state);
                }
            }

            sys::enable_raw_input_mode();
            install_panic_hook();

            let mut stdout = io::stdout().lock();
            stdout.write_all(b"\x1b[?1049h\x1b[?25l\x1b[0m\x1b[2J\x1b[H")?;
            stdout.flush()?;
            IN_ALT_SCREEN.store(true, Ordering::SeqCst);
        }

        Ok(Self { is_tty })
    }

    pub fn is_tty(&self) -> bool {
        self.is_tty
    }

    pub fn size(&self) -> (usize, usize) {
        sys::query_terminal_size().unwrap_or((100, 32))
    }

    pub fn should_terminate(&self) -> bool {
        sys::terminate_requested()
    }

    pub fn poll_input(&self) -> Vec<InputEvent> {
        if !self.is_tty {
            return Vec::new();
        }

        let mut events = Vec::new();
        let mut buf = [0u8; 32];

        loop {
            let n = sys::read_nonblocking_stdin(&mut buf);
            if n == 0 {
                break;
            }
            input::parse_input_bytes(&buf[..n], &mut events);
        }

        events
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}

pub fn restore_terminal() {
    if IN_ALT_SCREEN.swap(false, Ordering::SeqCst) {
        let mut stdout = io::stdout().lock();
        let _ = stdout.write_all(b"\x1b[?2026l\x1b[0m\x1b[?25h\x1b[?1049l");
        let _ = stdout.flush();
    }

    if let Ok(mut guard) = SAVED_STTY.lock() {
        if let Some(saved) = guard.take() {
            sys::restore_stty_state(&saved);
        }
    }
}

fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        restore_terminal();
        default_hook(info);
    }));
}
