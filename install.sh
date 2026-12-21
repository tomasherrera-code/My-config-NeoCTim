#!/usr/bin/env bash
set -euo pipefail

REPO="https://github.com/tomasherrera-code/My-config-NeoCTim.git"
BRANCH="${1:-PC-home-config}"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
DEST="$CONFIG_DIR/nvim"

command -v git >/dev/null 2>&1 || { echo "Error: git no está instalado." >&2; exit 1; }
command -v nvim >/dev/null 2>&1 || { echo "Error: nvim no está instalado." >&2; exit 1; }

if [ -e "$DEST" ]; then
  BACKUP="$DEST.bak-$(date +%Y%m%d-%H%M%S)"
  mv "$DEST" "$BACKUP"
  echo "Backup de la config anterior: $BACKUP"
fi

TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT

git clone --depth 1 --branch "$BRANCH" "$REPO" "$TMP/nvim"
mkdir -p "$CONFIG_DIR"
mv "$TMP/nvim" "$DEST"

if [ -f "$DEST/tools/nvim-plugin-installer/Cargo.toml" ] && command -v cargo >/dev/null 2>&1; then
  echo "Compilando nvim-plugin-installer..."
  cargo build --release --manifest-path "$DEST/tools/nvim-plugin-installer/Cargo.toml"
  mkdir -p "$HOME/.local/bin"
  ln -sf "$DEST/tools/nvim-plugin-installer/target/release/nvim-plugin-installer" "$HOME/.local/bin/nvim-plugin-installer"
  echo "nvim-plugin-installer instalado en ~/.local/bin/nvim-plugin-installer"
fi

echo "Config '$BRANCH' instalada en $DEST"
echo "Abrí 'nvim' para que lazy.nvim y NvChad descarguen los plugins y compilen base46."
