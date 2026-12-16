//! The core [`ToomlyModule`] trait defining the module seam.

use crate::{ModuleConfig, ModuleManifest, NotchCard, Result};

/// Output returned when a module handles a Command Bar or CLI action.
#[derive(Debug, Clone)]
pub struct CommandOutput {
    /// Short human-readable status message.
    pub message: String,
    /// Optional structured payload for UI or scripts.
    pub data: Option<serde_json::Value>,
}

impl CommandOutput {
    /// Creates a plain-text command output.
    #[must_use]
    pub fn text(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
            data: None,
        }
    }
}

/// Execution context passed to modules during lifecycle hooks.
///
/// Holds only the module's own configuration and platform metadata so modules
/// stay isolated and testable.
#[derive(Debug, Clone)]
pub struct ModuleContext {
    /// Active configuration for this module.
    pub config: ModuleConfig,
    /// Detected Linux distro ID (e.g., `"arch"`).
    pub distro_id: String,
    /// Detected desktop/compositor ID (e.g., `"gnome"`).
    pub desktop_id: String,
}

/// Deep-module interface implemented by every Toomly utility.
///
/// # Lifecycle Guarantees
/// - Disabled modules never receive `on_tick` calls and must not spawn threads.
/// - `on_enable` and `on_disable` must be idempotent.
pub trait ToomlyModule: Send + Sync {
    /// Returns the static manifest describing this module.
    fn manifest(&self) -> ModuleManifest;

    /// Called once when the module transitions from disabled to enabled.
    ///
    /// # Errors
    /// Returns an error if required Linux hooks cannot be initialized.
    fn on_enable(&mut self, ctx: &ModuleContext) -> Result<()>;

    /// Called when the module is disabled; must release any held resources.
    ///
    /// # Errors
    /// Returns an error if cleanup fails.
    fn on_disable(&mut self) -> Result<()>;

    /// Periodic update called only while enabled and only if `tick_interval_ms` is `Some`.
    ///
    /// # Errors
    /// Returns an error if sampling fails.
    fn on_tick(&mut self, _ctx: &ModuleContext) -> Result<()> {
        Ok(())
    }

    /// Handles a command from the Command Bar, Notch action, or CLI.
    ///
    /// # Errors
    /// Returns an error if the command is unknown or fails to execute.
    fn handle_command(&mut self, command: &str, args: &[String]) -> Result<CommandOutput>;

    /// Returns an optional live card for the Notch Bubble when enabled.
    #[must_use]
    fn notch_card(&self) -> Option<NotchCard> {
        None
    }
}
