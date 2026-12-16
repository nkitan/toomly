---
title: Architecture & Deep Modules
description: Workspace layout, deep-module seams, and zero-overhead lifecycle design.
category: architecture
status: active
---

# Architecture & Deep Modules

Toomly is structured as a five-crate Rust workspace designed around **deep modules**: small, stable interfaces hiding Linux subsystem complexity.

## Workspace Crates

| Crate | Role | Key Seams |
| :--- | :--- | :--- |
| `toomly-sdk` | Core traits, manifests, capability types, and Notch view models | `ToomlyModule`, `ModuleManifest`, `Capability`, `NotchCard` |
| `toomly-platform` | Native Linux hooks and distro/desktop adapters | `PlatformInfo`, `PackageBackend`, `ProcSampler`, `gnome` |
| `toomly-modules` | All opt-in/opt-out utilities, `ModuleRegistry`, and `ai_forge` | `ModuleRegistry`, `FeatureSpec` |
| `toomly-ui` | GTK4 + libadwaita + `gtk4-layer-shell` Notch Bubble & Control Center | `build_notch_window`, `build_control_center` |
| `toomly-app` | Binary entrypoint (`toomly` GUI + CLI + `forge` + `doctor`) | `main`, `run_cli` |

## Zero-Idle Lifecycle

1. Every module starts with its `default_enabled` flag (overridden by `$XDG_CONFIG_HOME/toomly/config.toml`).
2. `ModuleRegistry::tick_enabled()` iterates **only** over modules that are both `enabled == true` and declare `tick_interval_ms: Some(...)`.
3. Disabling a module invokes `on_disable()`, releasing any held OS resources (e.g., `SleepInhibitor` child locks or in-memory clipboard buffers).
