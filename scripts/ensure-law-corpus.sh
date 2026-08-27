#!/usr/bin/env bash
# Ensure products/law-hermes/data/law-corpus.sqlite exists for packaging / GUI.
# Used by build-dmg.sh / build-windows.sh (Phase C).
#
# Usage (repo root):
#   scripts/ensure-law-corpus.sh
#   scripts/ensure-law-corpus.sh --require   # fail if missing (no auto-build)
#   scripts/ensure-law-corpus.sh --build     # run build-law-corpus.py if missing

set -euo pipefail

ROOT="$(cd "$(dirname "$0")/.." && pwd)"
DATA="$ROOT/products/law-hermes/data"
SQLITE="$DATA/law-corpus.sqlite"
MANIFEST="$DATA/MANIFEST.json"

MODE="check" # check | require | build
for arg in "$@"; do
  case "$arg" in
    --require) MODE="require" ;;
    --build) MODE="build" ;;
    -h|--help)
      sed -n '2,12p' "$0"
      exit 0
      ;;
  esac
done

if [ -f "$SQLITE" ]; then
  SIZE="$(du -h "$SQLITE" | cut -f1)"
  VER="?"
  if command -v sqlite3 >/dev/null 2>&1; then
    VER="$(sqlite3 "$SQLITE" "SELECT value FROM meta WHERE key='pack_version' LIMIT 1;" 2>/dev/null || echo "?")"
  elif [ -f "$MANIFEST" ]; then
    VER="$(python3 -c "import json;print(json.load(open('$MANIFEST')).get('pack_version','?'))" 2>/dev/null || echo "?")"
  fi
  echo "OK law-corpus: $SQLITE ($SIZE, pack_version=$VER)"
  exit 0
fi

case "$MODE" in
  require)
    cat >&2 <<EOF
ERROR: missing law corpus at:
  $SQLITE

Build it first:
  python3 scripts/build-law-corpus.py

Or re-run with auto-build:
  scripts/ensure-law-corpus.sh --build
EOF
    exit 1
    ;;
  build)
    echo "==> law-corpus.sqlite missing — running scripts/build-law-corpus.py"
    python3 "$ROOT/scripts/build-law-corpus.py"
    if [ ! -f "$SQLITE" ]; then
      echo "ERROR: build-law-corpus.py did not produce $SQLITE" >&2
      exit 1
    fi
    echo "OK law-corpus built: $SQLITE"
    exit 0
    ;;
  *)
    cat >&2 <<EOF
WARN: missing law corpus at $SQLITE
  Packaging will fail. Run:
    python3 scripts/build-law-corpus.py
  or:
    scripts/ensure-law-corpus.sh --build
EOF
    exit 1
    ;;
esac
