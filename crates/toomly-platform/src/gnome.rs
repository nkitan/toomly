//! GNOME / Mutter desktop hooks via `gsettings` and session D-Bus.
//!
//! Designed so other compositors (KDE, Sway, Hyprland) can implement parallel
//! adapters without touching module logic.

use std::process::Command;

use toomly_sdk::{Result, SdkError};

/// Reads a `gsettings` key value.
///
/// # Errors
/// Returns an error if `gsettings` is unavailable or the schema/key fails.
pub fn gsettings_get(schema: &str, key: &str) -> Result<String> {
    let output = Command::new("gsettings")
        .args(["get", schema, key])
        .output()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke gsettings: {e}")))?;

    if !output.status.success() {
        return Err(SdkError::SystemHook(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

/// Writes a `gsettings` key value.
///
/// # Errors
/// Returns an error if `gsettings` fails to apply the key.
pub fn gsettings_set(schema: &str, key: &str, value: &str) -> Result<()> {
    let output = Command::new("gsettings")
        .args(["set", schema, key, value])
        .output()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke gsettings: {e}")))?;

    if !output.status.success() {
        return Err(SdkError::SystemHook(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }
    Ok(())
}

/// Applies mouse natural scrolling (independent of touchpad) on GNOME.
///
/// # Errors
/// Returns an error if `gsettings` cannot update `org.gnome.desktop.peripherals.mouse`.
pub fn set_mouse_natural_scroll(natural: bool) -> Result<()> {
    gsettings_set(
        "org.gnome.desktop.peripherals.mouse",
        "natural-scroll",
        if natural { "true" } else { "false" },
    )
}

/// Disables or restores mouse pointer acceleration on GNOME (`flat` vs `default`).
///
/// # Errors
/// Returns an error if `gsettings` fails.
pub fn set_mouse_accel_disabled(disabled: bool) -> Result<()> {
    let profile = if disabled { "'flat'" } else { "'default'" };
    gsettings_set(
        "org.gnome.desktop.peripherals.mouse",
        "accel-profile",
        profile,
    )
}

/// Enables or disables GNOME focus-follows-mouse (`sloppy` vs `click`).
///
/// # Errors
/// Returns an error if `gsettings` fails.
pub fn set_focus_follows_mouse(enabled: bool) -> Result<()> {
    let mode = if enabled { "'sloppy'" } else { "'click'" };
    gsettings_set("org.gnome.desktop.wm.preferences", "focus-mode", mode)
}

/// Enables or disables touchpad 3-finger middle-click emulation on GNOME.
///
/// # Errors
/// Returns an error if `gsettings` fails.
pub fn set_touchpad_middle_click(enabled: bool) -> Result<()> {
    gsettings_set(
        "org.gnome.desktop.peripherals.touchpad",
        "middle-click-emulation",
        if enabled { "true" } else { "false" },
    )
}
