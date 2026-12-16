#!/usr/bin/env bash
# Build the Toomly Rust workspace.
set -euo pipefail

MODE="${1:-debug}"
if [[ "$MODE" == "release" ]]; then
  cargo build --workspace --release
else
  cargo build --workspace
fi
