# AGENTS.md

Instructions for coding agents working in the `toomly` repository.

## Project invariants

- **Language & UI**: Rust workspace (`edition = "2021"`, `unsafe_code = "forbid"`). UI uses `gtk4`, `libadwaita`, and `gtk4-layer-shell`.
- **Public repo & privacy**: Keep all code, defaults, and docs free of PII, personal paths, credentials, and telemetry. Use XDG directories via `toomly_platform::paths`.
- **Zero-daemon modularity**: Hook directly into Linux subsystems (`/proc`, `/sys`, `gsettings`, D-Bus, PipeWire, `systemd-inhibit`). Disabled modules allocate no timers or threads.
- **Repo layout**: All scripts live in `./scripts/` only. All documentation (except `README.md` and `LICENSE`) lives in `docs/`.

## Git & commit standards

- **Atomic Conventional Commits**: Group related changes into one logical unit. Use imperative mood (`feat: add ...`, `fix: resolve ...`, `docs: ...`) with a subject line under 50 characters and a body explaining *why* when non-obvious.
- **Branching**: Work on short-lived branches (`feat/<slug>`, `fix/<slug>`, `chore/<slug>`) synced with `git pull --rebase origin main`; keep `main` clean and protected.
- **Safety**: Never commit secrets or PII, maintain `.gitignore`, self-review `git diff` before pushing, and use `--force-with-lease` only on personal feature branches.

## Verification

Run the full check suite before concluding work:

```bash
./scripts/check.sh
```

## Context pointers (read on demand)

- **Adding or modifying a module**: Read [docs/AI_FEATURE_GUIDE.md](docs/AI_FEATURE_GUIDE.md) and [docs/MODULES.md](docs/MODULES.md) before editing `crates/toomly-modules/`.
- **Changing module traits or seams**: Read [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) when modifying `crates/toomly-sdk/` or `ModuleRegistry`.
- **Adding Linux OS/DE hooks or supporting a new distro/compositor**: Read [docs/LINUX_HOOKS.md](docs/LINUX_HOOKS.md) and [docs/PORTABILITY.md](docs/PORTABILITY.md) before editing `crates/toomly-platform/`.
- **Editing Notch Bubble or Control Center UI**: Read [docs/UI_DESIGN_SYSTEM.md](docs/UI_DESIGN_SYSTEM.md) before modifying `crates/toomly-ui/`.
- **Security, capabilities, or PII rules**: Read [docs/SECURITY_AND_PRIVACY.md](docs/SECURITY_AND_PRIVACY.md).
