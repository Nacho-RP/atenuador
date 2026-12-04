#!/usr/bin/env bash
# Compila en release e instala `atenuador` en ~/.local/bin
set -euo pipefail
cd "$(dirname "$0")"

DEST_DIR="${DEST_DIR:-$HOME/.local/bin}"

echo "Compilando (release)…"
cargo build --release

mkdir -p "$DEST_DIR"
install -m 755 target/release/atenuador "$DEST_DIR/atenuador"

echo "Instalado en: $DEST_DIR/atenuador"

case ":$PATH:" in
    *":$DEST_DIR:"*) ;;
    *) echo "⚠ $DEST_DIR no está en PATH. Añade a tu .bashrc/.zshrc:"
       echo "    export PATH=\"\$HOME/.local/bin:\$PATH\"" ;;
esac
