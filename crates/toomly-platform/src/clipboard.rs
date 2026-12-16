//! Native Linux clipboard read/write hooks for Wayland and X11.

use std::io::Write;
use std::process::{Command, Stdio};

use toomly_sdk::{Result, SdkError};

/// Reads the current plain-text clipboard via `wl-paste` (Wayland) or `xclip` (X11).
#[must_use]
pub fn read_text() -> Option<String> {
    if let Ok(out) = Command::new("wl-paste").args(["--no-newline"]).output() {
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).to_string());
        }
    }
    if let Ok(out) = Command::new("xclip")
        .args(["-o", "-selection", "clipboard"])
        .output()
    {
        if out.status.success() {
            return Some(String::from_utf8_lossy(&out.stdout).to_string());
        }
    }
    None
}

/// Writes plain text to the system clipboard via `wl-copy` or `xclip`.
///
/// # Errors
/// Returns an error if neither `wl-copy` nor `xclip` succeeds.
pub fn write_text(text: &str) -> Result<()> {
    for (bin, args) in [
        ("wl-copy", &[][..]),
        ("xclip", &["-selection", "clipboard"][..]),
    ] {
        if let Ok(mut child) = Command::new(bin)
            .args(args)
            .stdin(Stdio::piped())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(text.as_bytes());
            }
            if child.wait().is_ok_and(|s| s.success()) {
                return Ok(());
            }
        }
    }
    Err(SdkError::SystemHook(
        "no clipboard tool found (install wl-clipboard or xclip)".into(),
    ))
}
