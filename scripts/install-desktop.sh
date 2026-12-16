#!/usr/bin/env bash
# Install the Toomly desktop entry into XDG applications.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
APP_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"

mkdir -p "$APP_DIR"
cp "$ROOT_DIR/data/org.toomly.App.desktop" "$APP_DIR/org.toomly.App.desktop"
echo "Installed desktop entry to $APP_DIR/org.toomly.App.desktop"
