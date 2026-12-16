//! MPRIS2 media player integration via `playerctl` or session D-Bus.

use std::process::Command;

use toomly_sdk::{Result, SdkError};

/// Live media playback metadata for the Notch Bubble.
#[derive(Debug, Clone, Default)]
pub struct MediaNowPlaying {
    /// Active player name (e.g., `"spotify"`, `"firefox"`).
    pub player: String,
    /// Track title.
    pub title: String,
    /// Track artist.
    pub artist: String,
    /// Playback state (`"Playing"`, `"Paused"`, or `"Stopped"`).
    pub status: String,
}

/// Queries the active MPRIS2 player without running a persistent daemon.
#[must_use]
pub fn query_now_playing() -> Option<MediaNowPlaying> {
    let output = Command::new("playerctl")
        .args([
            "metadata",
            "--format",
            "{{playerName}}\t{{status}}\t{{title}}\t{{artist}}",
        ])
        .output()
        .ok()?;

    if !output.status.success() {
        return None;
    }
    let line = String::from_utf8_lossy(&output.stdout);
    let mut parts = line.trim().splitn(4, '\t');
    let player = parts.next()?.to_string();
    let status = parts.next().unwrap_or("Stopped").to_string();
    let title = parts.next().unwrap_or("No media").to_string();
    let artist = parts.next().unwrap_or("").to_string();

    Some(MediaNowPlaying {
        player,
        title,
        artist,
        status,
    })
}

/// Sends a transport command (`play-pause`, `next`, `previous`) via MPRIS2.
///
/// # Errors
/// Returns an error if `playerctl` is missing or fails.
pub fn send_transport(action: &str) -> Result<()> {
    let allowed = matches!(action, "play-pause" | "next" | "previous");
    if !allowed {
        return Err(SdkError::Config(format!(
            "unsupported media action: {action}"
        )));
    }
    let status = Command::new("playerctl")
        .arg(action)
        .status()
        .map_err(|e| SdkError::SystemHook(format!("failed to invoke playerctl: {e}")))?;

    if !status.success() {
        return Err(SdkError::SystemHook(format!("playerctl {action} failed")));
    }
    Ok(())
}
