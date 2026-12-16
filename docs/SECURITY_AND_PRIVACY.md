---
title: Security & Privacy Model
description: Local-first privacy guarantees, capability boundaries, unsafe-code ban, and PII hygiene.
category: security
status: active
---

# Security & Privacy Model

Toomly is designed for public open-source distribution with zero telemetry and zero PII leakage.

## Core Guarantees

1. **No `unsafe` Rust**: `unsafe_code = "forbid"` is enforced workspace-wide in `Cargo.toml`.
2. **Explicit Capability Model**: Every module declares its Linux subsystem requirements via `toomly_sdk::Capability`. Network access is omitted from default capabilities.
3. **Local-First State**: Configuration, file shelf items, and caches stay strictly under XDG directories (`$XDG_CONFIG_HOME/toomly`, `$XDG_DATA_HOME/toomly`, `$XDG_CACHE_HOME/toomly`).
4. **No Hardcoded Personal Data**: `.gitignore` excludes `.env*`, `*.db`, `*.sqlite*`, logs, and local state files. `./scripts/check-pii.sh` scans for accidental personal paths or tokens.
5. **Input Validation**: `ai_forge::FeatureSpec::validate()` rejects non-kebab-case IDs and path-traversal characters before writing any generated file.
