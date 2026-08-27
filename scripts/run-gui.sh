#!/usr/bin/env bash
# 乐彼AI-超级律师 GUI：build ui/dist → cargo run（默认加载 dist，不依赖 :5173）
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
UI_DIR="$ROOT/crates/hermes-gui/ui"

if [ ! -d "$UI_DIR/node_modules" ]; then
  echo "==> npm install"
  (cd "$UI_DIR" && npm install)
fi
echo "==> Building frontend → ui/dist"
(cd "$UI_DIR" && npm run build)
test -f "$UI_DIR/dist/index.html"

echo "==> Starting 乐彼AI-超级律师 (data: ~/.lebi-superlawyer)"
cd "$ROOT"
exec cargo run -p hermes-gui "$@"
