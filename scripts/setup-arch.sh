#!/usr/bin/env bash
# Install Arch Linux system dependencies and Rust toolchain for Toomly.
set -euo pipefail

PACKAGES=(
  base-devel
  pkgconf
  gtk4
  libadwaita
  gtk4-layer-shell
  playerctl
  pipewire-pulse
)

if ! command -v rustup >/dev/null 2>&1; then
  PACKAGES+=(rustup)
fi

sudo pacman -S --needed --noconfirm "${PACKAGES[@]}"

if ! rustup toolchain list | grep -q stable; then
  rustup default stable
fi

echo "Toomly Arch Linux dependencies are ready."
