//! Native Linux screenshot trigger via XDG Desktop Portal / GNOME / `grim`.

use std::process::Command;

use toomly_sdk::{Result, SdkError};

/// Triggers an interactive screenshot using the desktop's native portal or tool.
///
/// # Errors
/// Returns an error if no supported screenshot backend is available.
pub fn take_screenshot_interactive() -> Result<String> {
    // 1. Try XDG Desktop Portal Screenshot via gdbus (works on GNOME Wayland & KDE)
    if let Ok(status) = Command::new("gdbus")
        .args([
            "call",
            "--session",
            "--dest",
            "org.freedesktop.portal.Desktop",
            "--object-path",
            "/org/freedesktop/portal/desktop",
            "--method",
            "org.freedesktop.portal.Screenshot.Screenshot",
            "",
            "{'interactive': <true>}",
        ])
        .status()
    {
        if status.success() {
            return Ok("Opened native portal screenshot".to_string());
        }
    }

    // 2. Fallback to gnome-screenshot or grim
    for (bin, args) in [
        ("gnome-screenshot", &["--interactive"][..]),
        ("grim", &[][..]),
    ] {
        if let Ok(status) = Command::new(bin).args(args).status() {
            if status.success() {
                return Ok(format!("Screenshot captured via {bin}"));
            }
        }
    }

    Err(SdkError::SystemHook(
        "no screenshot backend available (gdbus portal, gnome-screenshot, or grim)".into(),
    ))
}
