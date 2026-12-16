---
title: Linux Subsystem Hooks
description: How Toomly integrates directly with Linux kernel, D-Bus, PipeWire, and GNOME APIs.
category: platform
status: active
---

# Linux Subsystem Hooks

Toomly avoids spawning separate background daemons by reading kernel files and invoking standard Linux interfaces directly from the active module.

| Feature | Linux Interface | Implementation |
| :--- | :--- | :--- |
| CPU, RAM, Net | `/proc/stat`, `/proc/meminfo`, `/proc/net/dev` | `toomly_platform::procfs::ProcSampler` |
| Thermals & Fans | `/sys/class/thermal`, `/sys/class/hwmon` | `toomly_platform::procfs` |
| Media Controls | MPRIS2 (`playerctl` / session D-Bus) | `toomly_platform::media` |
| Per-App Audio | PipeWire-Pulse / PulseAudio (`pactl --format=json`) | `toomly_platform::audio` |
| Keep Awake | `systemd-inhibit --what=idle:sleep` | `toomly_platform::power::SleepInhibitor` |
| Input & Windows | `gsettings` (`org.gnome.desktop.peripherals.*`, `org.gnome.mutter`) | `toomly_platform::gnome` |
| Package Cleaner | `pacman -Qtdq`, `/var/cache/pacman/pkg` | `toomly_platform::packages::PacmanAdapter` |
