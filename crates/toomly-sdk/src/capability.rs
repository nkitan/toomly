//! Explicit Linux capability declarations for Toomly modules.
//!
//! Modules only receive access to the Linux subsystems they declare in their
//! [`ModuleManifest`]. Network access is intentionally omitted from default
//! capabilities to preserve a strict local-first privacy boundary.

use serde::{Deserialize, Serialize};

/// A Linux subsystem capability that a module may request.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Capability {
    /// Read-only access to `/proc` and `/sys` kernel telemetry.
    ProcSysFs,
    /// Session D-Bus access (MPRIS2, Notifications, GNOME Shell, Portal).
    DBusSession,
    /// System D-Bus access (e.g., `org.freedesktop.login1` sleep inhibition).
    DBusSystem,
    /// GNOME `gsettings` / `dconf` read-write for desktop & peripheral tuning.
    GSettings,
    /// `PipeWire` / `PulseAudio` control for per-app volume and routing.
    AudioControl,
    /// Local package manager queries and cache cleanup (e.g., `pacman`).
    PackageManager,
    /// Local-only clipboard monitoring and URL tracker sanitization.
    ClipboardLocal,
    /// Local temporary file shelf storage under XDG data/cache.
    FileShelf,
    /// Keyboard/mouse input rule configuration (libinput / evdev / gsettings).
    InputTuning,
    /// Local developer/AI agent session file inspection (opt-in, no PII).
    LocalAgentTelemetry,
}

impl Capability {
    /// Human-readable description of what this capability accesses.
    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::ProcSysFs => "Read-only kernel metrics from /proc and /sys",
            Self::DBusSession => "Session D-Bus (MPRIS2 media, notifications, desktop shell)",
            Self::DBusSystem => "System D-Bus (logind power inhibition)",
            Self::GSettings => "Desktop settings via gsettings/dconf",
            Self::AudioControl => "PipeWire/PulseAudio per-app volume & routing",
            Self::PackageManager => "System package query and cache cleanup",
            Self::ClipboardLocal => "Local-only clipboard history & tracking-param cleaner",
            Self::FileShelf => "Temporary drag-and-drop file shelf in XDG data dir",
            Self::InputTuning => "Mouse & keyboard behavior tuning",
            Self::LocalAgentTelemetry => "Opt-in local AI agent activity & token counters",
        }
    }
}
