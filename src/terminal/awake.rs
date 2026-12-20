use std::process::{Child, Command, Stdio};

pub struct KeepAwakeGuard {
    child: Option<Child>,
}

impl KeepAwakeGuard {
    pub fn acquire() -> Self {
        Self {
            child: spawn_inhibitor(),
        }
    }

    pub fn is_active(&self) -> bool {
        self.child.is_some()
    }
}

impl Drop for KeepAwakeGuard {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

#[cfg(target_os = "macos")]
fn spawn_inhibitor() -> Option<Child> {
    let pid = std::process::id().to_string();
    Command::new("caffeinate")
        .args(["-d", "-i", "-w", &pid])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

#[cfg(target_os = "linux")]
fn spawn_inhibitor() -> Option<Child> {
    Command::new("systemd-inhibit")
        .args([
            "--what=idle",
            "--who=bonsai",
            "--why=bonsai keep-awake mode",
            "--mode=block",
            "cat",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .ok()
}

#[cfg(not(any(target_os = "macos", target_os = "linux")))]
fn spawn_inhibitor() -> Option<Child> {
    None
}
