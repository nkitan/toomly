---
title: Portability to Other Distros & Compositors
description: How to extend Toomly's platform adapters to KDE Plasma, Sway, Hyprland, Debian, and Fedora.
category: platform
status: active
---

# Portability to Other Distros & Compositors

Toomly separates OS and desktop-specific logic into `crates/toomly-platform/` behind `PlatformInfo` and trait seams.

## Adding a Package Manager Adapter

Implement `toomly_platform::packages::PackageBackend` for your distro (e.g., `AptAdapter` for Debian/Ubuntu using `apt-get` / `dpkg`, `DnfAdapter` for Fedora) and dispatch on `PlatformInfo::detect().distro` inside `PackageCleanerModule`.

## Adding a Compositor / Desktop Adapter

`PlatformInfo::detect().desktop` already identifies:

- `DesktopEnvironment::Gnome`
- `DesktopEnvironment::Kde`
- `DesktopEnvironment::Hyprland`
- `DesktopEnvironment::Sway`

To add window-tiling or input-tuning support for another compositor:

1. Create a module in `crates/toomly-platform/src/` (e.g., `hyprland.rs` or `kde.rs`).
2. Route `InputTunerModule` and `WindowDockModule` based on `ctx.desktop_id`.
3. Keep `gtk4-layer-shell` enabled — Sway, Hyprland, and KDE Wayland (with layer-shell) support `Edge::Top` overlay anchoring natively.
