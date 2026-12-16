---
title: AI-Native Feature Generation Guide
description: How AI agents and developers scaffold, validate, and register new Toomly modules.
category: ai-forge
status: active
---

# AI-Native Feature Generation (`toomly forge`)

Toomly includes a built-in feature generator (`crates/toomly-modules/src/ai_forge.rs`) so an AI agent can add new native utilities consistently and safely.

## Workflow

1. Author a `FeatureSpec` JSON file (see [`templates/feature-module/spec.example.json`](../templates/feature-module/spec.example.json)):
   - `id`: strict lowercase kebab-case (`[a-z0-9-]+`)
   - `capabilities`: explicit `toomly_sdk::Capability` list (never request unused capabilities)
   - `ui_slot`: `notch_page`, `control_center`, `command_bar`, or `settings_only`
2. Scaffold the module:
   ```bash
   ./scripts/new-feature.sh path/to/spec.json
   ```
3. Register the generated module in `crates/toomly-modules/src/lib.rs` and `ModuleRegistry::with_builtins()` in `crates/toomly-modules/src/registry.rs`.
4. Implement `on_enable`, `on_disable`, `handle_command`, and optional `notch_card`.
5. Run `./scripts/check.sh` to verify formatting, clippy lints, tests, and PII hygiene.
