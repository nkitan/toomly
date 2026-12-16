//! XDG-compliant local paths with zero hardcoded personal paths.

use std::path::PathBuf;

/// Returns `$XDG_CONFIG_HOME/toomly` (or `~/.config/toomly`).
#[must_use]
pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("toomly")
}

/// Returns `$XDG_DATA_HOME/toomly` (or `~/.local/share/toomly`).
#[must_use]
pub fn data_dir() -> PathBuf {
    dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("toomly")
}

/// Returns `$XDG_CACHE_HOME/toomly` (or `~/.cache/toomly`).
#[must_use]
pub fn cache_dir() -> PathBuf {
    dirs::cache_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("toomly")
}

/// Returns the temporary file shelf directory under XDG data.
#[must_use]
pub fn shelf_dir() -> PathBuf {
    data_dir().join("shelf")
}

/// Returns the primary configuration file path (`config.toml`).
#[must_use]
pub fn config_file() -> PathBuf {
    config_dir().join("config.toml")
}
