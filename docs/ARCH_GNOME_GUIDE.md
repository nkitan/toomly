---
title: Arch Linux & GNOME Guide
description: Setup, dependencies, Wayland/X11 notes, and troubleshooting on Arch + GNOME.
category: guide
status: active
---

# Arch Linux & GNOME Guide

Arch Linux + GNOME is Toomly's primary target environment.

## Dependencies

Run `./scripts/setup-arch.sh` to install:

- `rustup` (stable toolchain)
- `gtk4`, `libadwaita`, `gtk4-layer-shell`
- `playerctl` (MPRIS2 media controls)
- `pipewire-pulse` (per-app audio stream control via `pactl`)

## GNOME Wayland Notes

- **Top-Center Notch Bubble**: GNOME's Mutter compositor does not expose `wlr-layer-shell` natively. To anchor `"Toomly Notch"` at the top center of your primary monitor across all workspaces, install the included GNOME Shell extension:
  ```bash
  ./scripts/install-gnome-extension.sh
  ```
  On compositors that support `wlr-layer-shell` (Sway, Hyprland, cosmic-comp), `gtk4-layer-shell` anchors the pill to `Edge::Top` on `Layer::Overlay` automatically.
- **Dock Integration**: `window-dock` configures `org.gnome.shell.extensions.dash-to-dock` when installed, and `org.gnome.mutter` `edge-tiling` natively.

## CLI Diagnostics

```bash
cargo run -p toomly-app -- doctor
cargo run -p toomly-app -- list
```
