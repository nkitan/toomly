//! Built-in modular utilities and AI-native feature forge for Toomly.
//!
//! Every module is opt-in/opt-out via [`ModuleRegistry`]. Disabled modules
//! allocate no timers, threads, or system hooks.

pub mod ai_forge;
pub mod ai_monitor;
pub mod audio_mixer;
pub mod clipboard_cleaner;
pub mod command_bar;
pub mod file_shelf;
pub mod input_tuner;
pub mod keep_awake;
pub mod media_notch;
pub mod package_cleaner;
pub mod registry;
pub mod system_vitals;
pub mod window_dock;

pub use registry::ModuleRegistry;
