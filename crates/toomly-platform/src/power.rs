//! Power management and sleep inhibition via `systemd-inhibit` / `logind`.

use std::process::{Child, Command, Stdio};

use toomly_sdk::{Result, SdkError};

/// Holds an active `systemd-inhibit` lock until dropped.
#[derive(Debug)]
pub struct SleepInhibitor {
    child: Option<Child>,
}

impl SleepInhibitor {
    /// Acquires a native `systemd-inhibit` lock preventing idle & sleep.
    ///
    /// # Errors
    /// Returns an error if `systemd-inhibit` cannot be spawned.
    pub fn acquire(reason: &str) -> Result<Self> {
        let child = Command::new("systemd-inhibit")
            .args([
                "--what=idle:sleep",
                "--who=toomly",
                &format!("--why={reason}"),
                "--mode=block",
                "sleep",
                "infinity",
            ])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| SdkError::SystemHook(format!("failed to start systemd-inhibit: {e}")))?;

        Ok(Self { child: Some(child) })
    }

    /// Releases the sleep inhibition lock immediately.
    pub fn release(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}

impl Drop for SleepInhibitor {
    fn drop(&mut self) {
        self.release();
    }
}
