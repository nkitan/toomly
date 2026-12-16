---
title: Built-in Modules Reference
description: Complete catalog of Toomly's modular utilities, capabilities, and CLI commands.
category: reference
status: active
---

# Built-in Modules Reference

| Module ID | Category | Default | Capabilities | Summary |
| :--- | :--- | :--- | :--- | :--- |
| `system-vitals` | System & Audio | Enabled | `ProcSysFs` | CPU, RAM, thermal, fan, and network telemetry via `/proc` & `/sys` |
| `media-notch` | Notch & HUD | Enabled | `DBusSession` | Live MPRIS2 track pill and transport controls |
| `audio-mixer` | System & Audio | Disabled | `AudioControl` | Per-app PipeWire/PulseAudio volume control |
| `keep-awake` | System & Audio | Disabled | `DBusSystem` | Sleep/idle inhibition via `systemd-inhibit` |
| `input-tuner` | Mouse & Keyboard | Disabled | `GSettings`, `InputTuning` | Scroll inversion, flat mouse accel, focus-follows-mouse, snippets |
| `window-dock` | Windows & Dock | Enabled | `GSettings` | Edge tiling and GNOME dock click behavior |
| `clipboard-cleaner` | Productivity | Enabled | `ClipboardLocal` | Local clipboard history + URL tracking-parameter stripper |
| `file-shelf` | Productivity | Enabled | `FileShelf` | Temporary drag-and-drop file tray in XDG data dir |
| `command-bar` | Productivity | Enabled | None | Unit conversions and quick command dispatch |
| `package-cleaner` | System & Audio | Disabled | `PackageManager` | Orphaned packages and cache size inspector (`pacman`) |
| `ai-monitor` | AI & Custom | Disabled | `LocalAgentTelemetry` | Opt-in presence indicator for local AI coding tools |
