//! Extensible Linux package manager & cleaner adapters.
//!
//! Ships with [`PacmanAdapter`] for Arch Linux; additional distributions
//! implement [`PackageBackend`].

use std::process::Command;

use toomly_sdk::{Result, SdkError};

/// Summary of reclaimable package cache or orphaned packages.
#[derive(Debug, Clone, Default)]
pub struct CleanerReport {
    /// Human-readable backend name (e.g., `"pacman"`).
    pub backend: String,
    /// Number of orphaned packages detected.
    pub orphan_count: usize,
    /// Approximate cache size in mebibytes.
    pub cache_mib: u64,
}

/// Seam for distro-specific package inspection and cleanup.
pub trait PackageBackend: Send + Sync {
    /// Name of the package manager.
    fn name(&self) -> &'static str;

    /// Inspects orphaned packages and cache usage without mutating the system.
    ///
    /// # Errors
    /// Returns an error if the package manager command fails.
    fn inspect_cleanable(&self) -> Result<CleanerReport>;
}

/// Arch Linux `pacman` adapter.
#[derive(Debug, Default)]
pub struct PacmanAdapter;

impl PackageBackend for PacmanAdapter {
    fn name(&self) -> &'static str {
        "pacman"
    }

    fn inspect_cleanable(&self) -> Result<CleanerReport> {
        let orphans = Command::new("pacman")
            .args(["-Qtdq"])
            .output()
            .map_err(|e| SdkError::SystemHook(format!("failed to run pacman -Qtdq: {e}")))?;

        let orphan_count = if orphans.status.success() {
            String::from_utf8_lossy(&orphans.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count()
        } else {
            0
        };

        let cache_mib = dir_size_bytes("/var/cache/pacman/pkg") / (1024 * 1024);

        Ok(CleanerReport {
            backend: self.name().to_string(),
            orphan_count,
            cache_mib,
        })
    }
}

fn dir_size_bytes(path: &str) -> u64 {
    let Ok(entries) = std::fs::read_dir(path) else {
        return 0;
    };
    entries
        .flatten()
        .filter_map(|e| e.metadata().ok())
        .map(|m| m.len())
        .sum()
}
