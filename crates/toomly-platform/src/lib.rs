//! Native Linux subsystem hooks and extensible distro/desktop adapters.
//!
//! `toomly-platform` isolates all OS, compositor, and desktop-environment
//! interactions behind clean seams. Primary support targets **Arch Linux + GNOME**
//! (Wayland & X11), while trait-based adapters allow straightforward extension
//! to KDE Plasma, Sway, Hyprland, Fedora, Debian/Ubuntu, and NixOS.

pub mod audio;
pub mod capture;
pub mod clipboard;
pub mod detect;
pub mod gnome;
pub mod media;
pub mod packages;
pub mod paths;
pub mod power;
pub mod procfs;

pub use detect::{DesktopEnvironment, DistroFamily, PlatformInfo, SessionType};
