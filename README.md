# Toomly

**Toomly** is a modular, local-first Linux utility suite and interactive **Notch Bubble** built in Rust with GTK4, libadwaita, and `gtk4-layer-shell`.

Designed for **Arch Linux + GNOME** first and architected with clean platform seams for every Linux distribution and Wayland/X11 compositor, Toomly hooks directly into native Linux subsystems (`/proc`, `/sys`, `gsettings`, MPRIS2, PipeWire/PulseAudio, `systemd-inhibit`, and `pacman`) instead of spawning heavy background daemons.

## Highlights

- **Interactive Notch Bubble**: Top-center glassmorphic pill displaying live media controls, CPU/RAM/thermal vitals, Keep Awake status, File Shelf, and local AI tool indicators.
- **Zero-Idle Modularity**: Every utility implements `ToomlyModule`. Disabled modules allocate zero timers, zero background threads, and zero system hooks.
- **Native Linux Hooks**: Direct kernel telemetry, PipeWire per-app audio mixing, `systemd-inhibit` sleep locks, GNOME mouse/touchpad/window tuning, and local-first clipboard URL sanitization.
- **AI-Native Feature Forge**: Scaffold, validate, and register new modules natively via `toomly forge <spec.json>` or `./scripts/new-feature.sh`.
- **Privacy-First**: 100% local execution, zero telemetry, zero accounts, and automated PII hygiene checks.

## Quick Start (Arch + GNOME)

```bash
./scripts/setup-arch.sh
./scripts/build.sh release
cargo run -p toomly-app
```

## Documentation

All detailed documentation lives in [`docs/`](docs/):

- [Architecture & Deep Modules](docs/ARCHITECTURE.md)
- [UI Design System & Notch Bubble](docs/UI_DESIGN_SYSTEM.md)
- [Linux Subsystem Hooks](docs/LINUX_HOOKS.md)
- [Arch Linux & GNOME Guide](docs/ARCH_GNOME_GUIDE.md)
- [Portability to Other Distros & Compositors](docs/PORTABILITY.md)
- [AI-Native Feature Generation (`toomly forge`)](docs/AI_FEATURE_GUIDE.md)
- [Security & Privacy Model](docs/SECURITY_AND_PRIVACY.md)
- [Built-in Modules Reference](docs/MODULES.md)

## License

Licensed under the [GNU General Public License v3.0 or later](LICENSE).
