#!/usr/bin/env bash
# Run formatting, lints, unit tests, and PII hygiene checks.
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

"$SCRIPT_DIR/check-pii.sh"

if command -v cargo >/dev/null 2>&1; then
  cargo fmt --all --check
  cargo clippy --workspace --all-targets -- -D warnings
  cargo test --workspace
else
  echo "warning: cargo not found; skipped Rust checks (run scripts/setup-arch.sh first)" >&2
fi
