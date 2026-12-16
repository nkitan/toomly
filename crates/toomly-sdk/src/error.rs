//! Error types for the Toomly SDK and module runtime.

use thiserror::Error;

/// Unified result alias for SDK operations.
pub type Result<T> = std::result::Result<T, SdkError>;

/// Errors surfaced across module lifecycle, configuration, and platform hooks.
#[derive(Debug, Error)]
pub enum SdkError {
    /// A requested module could not be found in the registry.
    #[error("module not found: {0}")]
    ModuleNotFound(String),

    /// A module attempted an operation without declaring the required capability.
    #[error("capability denied for module '{module}': missing {capability:?}")]
    CapabilityDenied {
        /// Module identifier.
        module: String,
        /// Missing capability.
        capability: crate::Capability,
    },

    /// The current Linux desktop/distro adapter does not support this operation.
    #[error("unsupported on current platform ({platform}): {reason}")]
    UnsupportedPlatform {
        /// Detected platform identifier.
        platform: String,
        /// Explanation of what is missing.
        reason: String,
    },

    /// Configuration parsing or validation error.
    #[error("invalid configuration: {0}")]
    Config(String),

    /// Underlying system command or I/O failure.
    #[error("system hook failed: {0}")]
    SystemHook(String),
}
