---
title: UI Design System & Notch Bubble
description: Visual tokens, spring-physics motion parameters, and GTK4/libadwaita surfaces.
category: design
status: active
---

# UI Design System & Notch Bubble

Toomly pairs a dark obsidian glassmorphic **Dynamic Island / Notch Bubble** with a native **libadwaita NavigationSplitView** Control Center so the floating HUD feels sculptural while settings feel native to GNOME.

## Control Center

- **Sidebar Navigation**: `adw::NavigationSplitView` with a `navigation-sidebar` list for *All Modules* plus one row per module category (Notch & HUD, Windows & Dock, Mouse & Keyboard, System & Audio, Clipboard & Shelf, AI & Forge).
- **Command Bar**: Search entry and command result label stay pinned above the content stack, giving keyboard-driven access to every registered module command.
- **Module Rows**: Each `adw::ActionRow` shows the module icon, escaped name/summary markup, an optional quick-action button, and a switch wired to `ModuleRegistry::enable` / `disable`.
- **Crossfade Stack**: Category pages swap with a 160 ms crossfade for quiet, native-feeling transitions.

## Notch Bubble

- **Placement**: Anchored to `Edge::Top` on `Layer::Overlay` via `gtk4-layer-shell` on compatible Wayland compositors, relying on the GNOME Shell positioner extension or a borderless top-center floating window fallback on GNOME/Mutter or X11.
- **Collapsed Pill**: Displays up to two active `pill_summary` items (e.g., `CPU 12% • Track Title`) with tabular numerals (`font-variant-numeric: tabular-nums`) to prevent horizontal jitter.
- **Expanded Dynamic Island**: Slides down a drawer with pill-shaped page tabs, a swipeable/scrollable `Stack` of `NotchCard`s, metric tiles, and instant-feedback action buttons.

## Motion & Springs

| Interaction | Duration | Curve |
| :--- | :--- | :--- |
| Drawer expand/collapse | 240 ms | `RevealerTransitionType::SlideDown` |
| Card stack page switch | 200 ms | `StackTransitionType::SlideLeftRight` |
| Control Center category switch | 160 ms | `StackTransitionType::Crossfade` |
| CSS hover/press feedback | 160-240 ms | `cubic-bezier(0.22, 1, 0.36, 1)` |

`toomly_sdk::notch::SpringParams` retains two spring profiles for physics-driven
animations:

| Profile | Damping Ratio | Response (s) | Use Case |
| :--- | :--- | :--- | :--- |
| `CRITICALLY_DAMPED` | `1.0` | `0.34` | Expanding/collapsing the Notch Bubble without overshoot |
| `MOMENTUM_SWIPE` | `0.82` | `0.30` | Swipe/fling page transitions |

## Visual Tokens (`crates/toomly-ui/src/style.css`)

- **Surface**: `rgba(12, 14, 18, 0.97)` to `rgba(5, 6, 9, 0.96)` gradient
- **Hairline Border**: `1px solid rgba(255, 255, 255, 0.14)`
- **Corner Radius**: `24px` (pill), `16px` (cards), `11px` (metric tiles), `999px` (tabs)
- **Accent / Capability Badge**: `alpha(@accent_bg_color, 0.16)` background with `@accent_color` text
- **Typography**: system sans, tabular numerals for all metric values; secondary text at 64% white
