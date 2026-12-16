#!/usr/bin/env bash
# Scaffold a new Toomly module from a FeatureSpec JSON file.
set -euo pipefail

if [[ $# -lt 1 ]]; then
  echo "Usage: $0 <path/to/feature-spec.json>" >&2
  exit 1
fi

cargo run -p toomly-app -- forge "$1"
