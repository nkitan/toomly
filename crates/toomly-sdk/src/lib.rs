//! Core SDK contracts for Toomly modules, capabilities, and notch surfaces.
//!
//! Every feature in Toomly is a deep module implementing [`ToomlyModule`].
//! Modules declare their required [`Capability`] set up front and allocate
//! zero background resources when disabled.

pub mod capability;
pub mod config;
pub mod error;
pub mod manifest;
pub mod module;
pub mod notch;

pub use capability::Capability;
pub use config::ModuleConfig;
pub use error::{Result, SdkError};
pub use manifest::{ModuleCategory, ModuleManifest, UiSlot};
pub use module::{CommandOutput, ModuleContext, ToomlyModule};
pub use notch::{NotchCard, NotchMetric, NotchPage, SpringParams};
