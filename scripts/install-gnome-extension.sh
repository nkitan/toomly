#!/usr/bin/env bash
# Install and enable the Toomly Notch top-center GNOME Shell extension.
set -euo pipefail

ROOT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
UUID="toomly-notch@toomly.org"
SRC_DIR="$ROOT_DIR/gnome-extension/$UUID"
DEST_DIR="${XDG_DATA_HOME:-$HOME/.local/share}/gnome-shell/extensions/$UUID"

mkdir -p "$(dirname "$DEST_DIR")"
rm -rf "$DEST_DIR"
cp -r "$SRC_DIR" "$DEST_DIR"

if command -v gnome-extensions >/dev/null 2>&1; then
  gnome-extensions enable "$UUID" || true
fi

echo "Installed $UUID to $DEST_DIR."
echo "Note: On GNOME Wayland, log out/in (or restart GNOME Shell) if the extension was newly added."
