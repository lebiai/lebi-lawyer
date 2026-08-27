#!/usr/bin/env bash
# Build a Windows NSIS installer (exe) of 乐彼AI-超级律师 / LEBI-superlawyer.
#
# Usage (on Windows with Rust + Node, or via cross-compile tooling):
#   scripts/build-windows.sh
#
# Output: target/release/bundle/nsis/*.exe
# Requires: Node + npm, `cargo install tauri-cli --version "^2.0" --locked`
#           On Windows: NSIS is pulled by tauri-cli as needed.

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UI_DIR="$ROOT/crates/hermes-gui/ui"
GUI_DIR="$ROOT/crates/hermes-gui"

if ! cargo tauri --version >/dev/null 2>&1; then
  cat >&2 <<'EOF'
cargo tauri not installed.

Install with:
  cargo install tauri-cli --version "^2.0" --locked
EOF
  exit 1
fi

# Phase C: 法规库 must be present so Tauri bundles it into installer resources
echo "==> Ensuring law corpus (法规库) for bundle"
bash "$ROOT/scripts/ensure-law-corpus.sh" --require

if [ ! -d "$UI_DIR/node_modules" ]; then
  echo "==> npm install (one-time, in $UI_DIR)"
  (cd "$UI_DIR" && npm install)
fi

echo "==> Building frontend (vite)"
(cd "$UI_DIR" && npm run build)

echo "==> Building 乐彼AI-超级律师 Windows installer"
cd "$GUI_DIR"
cargo tauri build --bundles nsis

NSIS_DIR="$ROOT/target/release/bundle/nsis"
EXE="$(ls -1t "$NSIS_DIR"/*.exe 2>/dev/null | head -n 1 || true)"
if [ -z "$EXE" ]; then
  echo "No .exe produced at $NSIS_DIR — check tauri output above." >&2
  exit 1
fi

# Phase C gate: unpacked/exe-dir resources when present
WIN_APP_DIR="$ROOT/target/release"
if [ -f "$WIN_APP_DIR/law-corpus.sqlite" ]; then
  echo "==> Verified 法规库 next to release binary: $(du -h "$WIN_APP_DIR/law-corpus.sqlite" | cut -f1)"
elif [ -d "$ROOT/target/release/bundle" ]; then
  FOUND="$(find "$ROOT/target/release" -name 'law-corpus.sqlite' 2>/dev/null | head -n 1 || true)"
  if [ -n "$FOUND" ]; then
    echo "==> Verified 法规库 in build tree: $FOUND ($(du -h "$FOUND" | cut -f1))"
  else
    echo "WARN: law-corpus.sqlite not found under target/release — check bundle.resources" >&2
  fi
fi

echo
echo "Built: $EXE"
echo "Size:  $(du -h "$EXE" | cut -f1)"
