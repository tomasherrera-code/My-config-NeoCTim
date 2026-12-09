#!/usr/bin/env bash
set -euo pipefail

REPO="https://github.com/tomasherrera-code/My-config-NeoCTim.git"
BRANCH="${1:-main}"
CONFIG_DIR="${XDG_CONFIG_HOME:-$HOME/.config}"
DEST="$CONFIG_DIR/nvim"

command -v git >/dev/null 2>&1 || { echo "Error: git no está instalado." >&2; exit 1; }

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

echo "Config '$BRANCH' instalada en $DEST"
