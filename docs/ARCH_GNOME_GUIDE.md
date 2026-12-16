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

- **Notch Bubble**: GNOME's Mutter compositor does not expose `wlr-layer-shell` natively, so `toomly-ui` automatically falls back to a top-center borderless floating window. On compositors that support `wlr-layer-shell` (Sway, Hyprland, cosmic-comp), `gtk4-layer-shell` anchors the pill to `Edge::Top` on `Layer::Overlay`.
- **Dock Integration**: `window-dock` configures `org.gnome.shell.extensions.dash-to-dock` when installed, and `org.gnome.mutter` `edge-tiling` natively.

## CLI Diagnostics

```bash
cargo run -p toomly-app -- doctor
cargo run -p toomly-app -- list
```
