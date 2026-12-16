//! Runtime detection of Linux distribution, desktop environment, and display server.

use std::env;
use std::fs;

/// Detected Linux distribution family.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DistroFamily {
    /// Arch Linux, EndeavourOS, CachyOS, Manjaro.
    Arch,
    /// Debian, Ubuntu, Pop!_OS, Linux Mint.
    Debian,
    /// Fedora, RHEL, Nobara.
    Fedora,
    /// NixOS.
    NixOs,
    /// Any other Linux distribution.
    Other(String),
}

impl DistroFamily {
    /// Canonical lowercase identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Arch => "arch",
            Self::Debian => "debian",
            Self::Fedora => "fedora",
            Self::NixOs => "nixos",
            Self::Other(name) => name.as_str(),
        }
    }
}

/// Detected desktop environment or Wayland compositor.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DesktopEnvironment {
    /// GNOME Shell / Mutter.
    Gnome,
    /// KDE Plasma / KWin.
    Kde,
    /// Hyprland wlroots/aquamarine compositor.
    Hyprland,
    /// Sway wlroots compositor.
    Sway,
    /// Any other desktop or window manager.
    Other(String),
}

impl DesktopEnvironment {
    /// Canonical lowercase identifier.
    #[must_use]
    pub fn id(&self) -> &str {
        match self {
            Self::Gnome => "gnome",
            Self::Kde => "kde",
            Self::Hyprland => "hyprland",
            Self::Sway => "sway",
            Self::Other(name) => name.as_str(),
        }
    }
}

/// Active display server protocol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SessionType {
    /// Native Wayland session.
    Wayland,
    /// Legacy X11 / Xorg session.
    X11,
    /// Headless or TTY session.
    Unknown,
}

/// Snapshot of the host Linux environment.
#[derive(Debug, Clone)]
pub struct PlatformInfo {
    /// Distribution family.
    pub distro: DistroFamily,
    /// Desktop environment or compositor.
    pub desktop: DesktopEnvironment,
    /// Display server protocol.
    pub session: SessionType,
}

impl PlatformInfo {
    /// Probes `/etc/os-release` and standard XDG environment variables.
    #[must_use]
    pub fn detect() -> Self {
        Self {
            distro: detect_distro(),
            desktop: detect_desktop(),
            session: detect_session(),
        }
    }
}

fn detect_distro() -> DistroFamily {
    let Ok(content) = fs::read_to_string("/etc/os-release") else {
        return DistroFamily::Other("unknown".to_string());
    };
    let mut id = String::new();
    let mut id_like = String::new();
    for line in content.lines() {
        if let Some(val) = line.strip_prefix("ID=") {
            id = val.trim_matches('"').to_ascii_lowercase();
        } else if let Some(val) = line.strip_prefix("ID_LIKE=") {
            id_like = val.trim_matches('"').to_ascii_lowercase();
        }
    }
    if id == "arch" || id_like.contains("arch") {
        DistroFamily::Arch
    } else if id == "debian" || id == "ubuntu" || id_like.contains("debian") {
        DistroFamily::Debian
    } else if id == "fedora" || id_like.contains("fedora") {
        DistroFamily::Fedora
    } else if id == "nixos" {
        DistroFamily::NixOs
    } else if id.is_empty() {
        DistroFamily::Other("linux".to_string())
    } else {
        DistroFamily::Other(id)
    }
}

fn detect_desktop() -> DesktopEnvironment {
    let raw = env::var("XDG_CURRENT_DESKTOP")
        .or_else(|_| env::var("DESKTOP_SESSION"))
        .unwrap_or_default()
        .to_ascii_lowercase();

    if raw.contains("gnome") {
        DesktopEnvironment::Gnome
    } else if raw.contains("kde") || raw.contains("plasma") {
        DesktopEnvironment::Kde
    } else if raw.contains("hyprland") {
        DesktopEnvironment::Hyprland
    } else if raw.contains("sway") {
        DesktopEnvironment::Sway
    } else if raw.is_empty() {
        DesktopEnvironment::Other("unknown".to_string())
    } else {
        DesktopEnvironment::Other(raw)
    }
}

fn detect_session() -> SessionType {
    match env::var("XDG_SESSION_TYPE")
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "wayland" => SessionType::Wayland,
        "x11" => SessionType::X11,
        _ => SessionType::Unknown,
    }
}
