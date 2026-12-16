//! PipeWire / PulseAudio per-application and master volume control hooks.

use std::process::Command;

use toomly_sdk::{Result, SdkError};

/// Represents an active audio playback stream (app sink-input).
#[derive(Debug, Clone)]
pub struct AppAudioStream {
    /// Stream index (`pactl` sink-input ID or PipeWire node ID).
    pub id: u32,
    /// Application display name.
    pub app_name: String,
    /// Volume percentage (`0..=150`).
    pub volume_percent: u32,
    /// Whether the stream is muted.
    pub muted: bool,
}

/// Lists active per-app audio streams via `pactl` (PipeWire-Pulse compatible).
///
/// # Errors
/// Returns an error if `pactl` is not installed or fails.
pub fn list_app_streams() -> Result<Vec<AppAudioStream>> {
    let output = Command::new("pactl")
        .args(["--format=json", "list", "sink-inputs"])
        .output()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke pactl: {e}")))?;

    if !output.status.success() {
        return Err(SdkError::SystemHook(
            String::from_utf8_lossy(&output.stderr).trim().to_string(),
        ));
    }

    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout)
        .map_err(|e| SdkError::SystemHook(format!("invalid pactl JSON: {e}")))?;

    let mut streams = Vec::new();
    if let Some(arr) = parsed.as_array() {
        for item in arr {
            let id = item
                .get("index")
                .and_then(serde_json::Value::as_u64)
                .and_then(|v| u32::try_from(v).ok())
                .unwrap_or(0);
            let app_name = item
                .pointer("/properties/application.name")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("Unknown App")
                .to_string();
            let muted = item
                .get("mute")
                .and_then(serde_json::Value::as_bool)
                .unwrap_or(false);
            let volume_percent = parse_pactl_volume_percent(item.get("volume"));

            streams.push(AppAudioStream {
                id,
                app_name,
                volume_percent,
                muted,
            });
        }
    }
    Ok(streams)
}

fn parse_pactl_volume_percent(volume_val: Option<&serde_json::Value>) -> u32 {
    let Some(obj) = volume_val.and_then(serde_json::Value::as_object) else {
        return 100;
    };
    let mut sum = 0_u32;
    let mut count = 0_u32;
    for channel in obj.values() {
        if let Some(pct_str) = channel
            .get("value_percent")
            .and_then(serde_json::Value::as_str)
        {
            if let Ok(pct) = pct_str.trim().trim_end_matches('%').parse::<u32>() {
                sum = sum.saturating_add(pct);
                count = count.saturating_add(1);
            }
        }
    }
    sum.checked_div(count).unwrap_or(100)
}

/// Sets per-app stream volume percentage (`0..=150`).
///
/// # Errors
/// Returns an error if `pactl` fails.
pub fn set_app_volume(stream_id: u32, percent: u32) -> Result<()> {
    let clamped = percent.min(150);
    let arg = format!("{clamped}%");
    let status = Command::new("pactl")
        .args(["set-sink-input-volume", &stream_id.to_string(), &arg])
        .status()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke pactl: {e}")))?;

    if !status.success() {
        return Err(SdkError::SystemHook(
            "pactl set-sink-input-volume failed".into(),
        ));
    }
    Ok(())
}

/// Toggles mute on a per-app stream.
///
/// # Errors
/// Returns an error if `pactl` fails.
pub fn toggle_app_mute(stream_id: u32) -> Result<()> {
    let status = Command::new("pactl")
        .args(["set-sink-input-mute", &stream_id.to_string(), "toggle"])
        .status()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke pactl: {e}")))?;

    if !status.success() {
        return Err(SdkError::SystemHook(
            "pactl set-sink-input-mute failed".into(),
        ));
    }
    Ok(())
}

/// Queries default sink master volume percentage via `pactl`.
#[must_use]
pub fn get_master_volume() -> Option<u32> {
    let output = Command::new("pactl")
        .args(["get-sink-volume", "@DEFAULT_SINK@"])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&output.stdout);
    for token in text.split_whitespace() {
        if let Some(num) = token.strip_suffix('%') {
            if let Ok(pct) = num.parse::<u32>() {
                return Some(pct);
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::parse_pactl_volume_percent;

    #[test]
    fn parses_average_channel_volume() {
        let json = serde_json::json!({
            "front-left": { "value_percent": "64%" },
            "front-right": { "value_percent": "66%" }
        });
        assert_eq!(parse_pactl_volume_percent(Some(&json)), 65);
    }
}
