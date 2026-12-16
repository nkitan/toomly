//! Declarative module manifest and UI placement metadata.

use serde::{Deserialize, Serialize};

use crate::Capability;

/// Logical category for organizing modules in the Control Center and docs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleCategory {
    /// Notch bubble widgets, HUDs, and live status pills.
    Notch,
    /// Window tiling, app switching, and dock enhancements.
    WindowsAndDock,
    /// Mouse acceleration, scroll inversion, snippets, and key remapping.
    Input,
    /// Per-app audio, system vitals, keep-awake, and system cleaners.
    SystemAndAudio,
    /// Clipboard history, file shelf, command bar, and capture tools.
    Productivity,
    /// AI agent telemetry and AI-generated custom modules.
    AiAndForge,
}

impl ModuleCategory {
    /// Human-readable label for UI grouping.
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Notch => "Notch & HUD",
            Self::WindowsAndDock => "Windows & Dock",
            Self::Input => "Mouse & Keyboard",
            Self::SystemAndAudio => "System & Audio",
            Self::Productivity => "Clipboard, Shelf & Launcher",
            Self::AiAndForge => "AI & Custom Modules",
        }
    }
}

/// Where a module surfaces in the Toomly UI.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UiSlot {
    /// Compact pill & expanded card inside the top Notch Bubble.
    NotchPage,
    /// Toggleable control card in the Control Center window.
    ControlCenter,
    /// Searchable action provider in the Command Bar.
    CommandBar,
    /// Background Linux hook with settings-only UI (no live widget).
    SettingsOnly,
}

/// Declarative metadata describing a Toomly module.
///
/// Both built-in modules and AI-generated modules provide this manifest so the
/// runtime, UI, and documentation generator treat them uniformly.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModuleManifest {
    /// Unique kebab-case identifier (e.g., `"system-vitals"`).
    pub id: String,
    /// Human-readable display name.
    pub name: String,
    /// Concise one-line summary of what the module does.
    pub summary: String,
    /// Semantic version of the module.
    pub version: String,
    /// Category for UI grouping.
    pub category: ModuleCategory,
    /// Primary UI slot.
    pub ui_slot: UiSlot,
    /// Symbolic icon name from the Freedesktop / Adwaita icon theme.
    pub icon_name: String,
    /// Whether the module is enabled by default on fresh installs.
    pub default_enabled: bool,
    /// Explicit Linux capabilities required by this module.
    pub capabilities: Vec<Capability>,
    /// Optional polling interval in milliseconds when enabled (`None` = event/command only).
    pub tick_interval_ms: Option<u64>,
}
