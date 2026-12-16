---
title: UI Design System & Notch Bubble
description: Visual tokens, spring-physics motion parameters, and GTK4/libadwaita surfaces.
category: design
status: active
---

# UI Design System & Notch Bubble

Toomly pairs a dark obsidian glassmorphic **Notch Bubble** with a native **libadwaita** Control Center so the floating HUD feels sculptural while settings feel native to GNOME.

## Notch Bubble

- **Placement**: Anchored to `Edge::Top` on `Layer::Overlay` via `gtk4-layer-shell` on compatible Wayland compositors, with automatic fallback to a borderless top-center `gtk4::ApplicationWindow` on GNOME/Mutter or X11.
- **Collapsed Pill**: Displays up to two active `pill_summary` items (e.g., `CPU 12% • Track Title`) with tabular numerals (`font-variant-numeric: tabular-nums`) to prevent horizontal jitter.
- **Expanded Card Drawer**: Reveals `NotchCard`s with metrics and instant-feedback action buttons (`scale(0.94)` on pointer-down).

## Motion & Springs

`toomly_sdk::notch::SpringParams` defines two motion profiles:

| Profile | Damping Ratio | Response (s) | Use Case |
| :--- | :--- | :--- | :--- |
| `CRITICALLY_DAMPED` | `1.0` | `0.34` | Expanding/collapsing the Notch Bubble without overshoot |
| `MOMENTUM_SWIPE` | `0.82` | `0.30` | Swipe/fling page transitions |

## Visual Tokens (`crates/toomly-ui/src/style.css`)

- **Surface**: `rgba(16, 18, 22, 0.90)`
- **Hairline Border**: `1px solid rgba(255, 255, 255, 0.12)`
- **Corner Radius**: `22px` (pill), `14px` (nested cards)
