#!/usr/bin/env bash
# Build a macOS .dmg of 乐彼AI-超级律师 / LEBI-superlawyer (Hermes GUI + embedded lawyer skills).
#
# Usage:    scripts/build-dmg.sh
# Output:   target/release/bundle/dmg/*.dmg
# Requires: macOS, Node + npm, `cargo install tauri-cli --version "^2.0" --locked`
#
# Optional signing + notarization (recommended for distribution):
#   export APPLE_SIGNING_IDENTITY="Developer ID Application: Your Name (TEAMID)"
#   export APPLE_ID="you@example.com"
#   export APPLE_TEAM_ID="TEAMID"
#   export APPLE_APP_SPECIFIC_PASSWORD="xxxx-xxxx-xxxx-xxxx"   # appleid.apple.com → App 专用密码
#   scripts/build-dmg.sh
#
# Ad-hoc sign only (still Gatekeeper-blocked for others, OK for local smoke):
#   SIGN_ADHOC=1 scripts/build-dmg.sh
#
# Universal (Intel + Apple Silicon):
#   rustup target add x86_64-apple-darwin
#   TAURI_TARGET=universal-apple-darwin scripts/build-dmg.sh

set -euo pipefail

if [ "$(uname)" != "Darwin" ]; then
  echo "DMG can only be built on macOS." >&2
  exit 1
fi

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

# Phase C: 法规库 must be present so Tauri bundles it into Resources
echo "==> Ensuring law corpus (法规库) for bundle"
bash "$ROOT/scripts/ensure-law-corpus.sh" --require

if [ ! -d "$UI_DIR/node_modules" ]; then
  echo "==> npm install (one-time, in $UI_DIR)"
  (cd "$UI_DIR" && npm install)
fi

echo "==> Building frontend (vite)"
(cd "$UI_DIR" && npm run build)

# Pass signing identity into Tauri when provided
TAURI_ARGS=(build --bundles dmg)
if [ -n "${APPLE_SIGNING_IDENTITY:-}" ]; then
  echo "==> Using APPLE_SIGNING_IDENTITY for codesign"
  export APPLE_SIGNING_IDENTITY
elif [ "${SIGN_ADHOC:-}" = "1" ]; then
  echo "==> Ad-hoc signing (-)"
  export APPLE_SIGNING_IDENTITY="-"
fi

echo "==> Building 乐彼AI-超级律师 DMG"
cd "$GUI_DIR"
if [ -n "${TAURI_TARGET:-}" ]; then
  cargo tauri "${TAURI_ARGS[@]}" --target "$TAURI_TARGET"
  BUNDLE_ROOT="$ROOT/target/$TAURI_TARGET/release/bundle"
else
  cargo tauri "${TAURI_ARGS[@]}"
  BUNDLE_ROOT="$ROOT/target/release/bundle"
fi

DMG_DIR="$BUNDLE_ROOT/dmg"
APP_DIR="$BUNDLE_ROOT/macos"
DMG="$(ls -1t "$DMG_DIR"/*.dmg 2>/dev/null | head -n 1 || true)"
APP="$(ls -1d "$APP_DIR"/*.app 2>/dev/null | head -n 1 || true)"

if [ -z "$DMG" ]; then
  echo "No .dmg produced at $DMG_DIR — check tauri output above." >&2
  exit 1
fi

# Phase C gate: 法规库 must ship inside the .app Resources
if [ -n "$APP" ]; then
  CORPUS_IN_APP="$APP/Contents/Resources/law-corpus.sqlite"
  if [ ! -f "$CORPUS_IN_APP" ]; then
    echo "ERROR: bundled app missing 法规库 at:" >&2
    echo "  $CORPUS_IN_APP" >&2
    echo "Check tauri.conf.json bundle.resources mapping." >&2
    exit 1
  fi
  echo "==> Verified 法规库 in app: $CORPUS_IN_APP ($(du -h "$CORPUS_IN_APP" | cut -f1))"
fi

# Installer download name must be ASCII (productName may stay Chinese for .app).
VER="$(grep -E '"version"' "$GUI_DIR/tauri.conf.json" | head -1 | sed -E 's/.*"version": *"([^"]+)".*/\1/')"
ARCH="$(uname -m)"
case "$ARCH" in
  arm64) ARCH_TAG="aarch64" ;;
  x86_64) ARCH_TAG="x64" ;;
  *) ARCH_TAG="$ARCH" ;;
esac
ENGLISH_DMG="$DMG_DIR/LEBI-superlawyer_${VER}_${ARCH_TAG}.dmg"
if [ "$(basename "$DMG")" != "$(basename "$ENGLISH_DMG")" ]; then
  rm -f "$ENGLISH_DMG"
  mv "$DMG" "$ENGLISH_DMG"
  DMG="$ENGLISH_DMG"
fi

echo
echo "Built DMG: $DMG"
echo "Size:      $(du -h "$DMG" | cut -f1)"
if [ -n "$APP" ]; then
  echo "App:       $APP"
fi

# --- Optional: notarize ---
if [ -n "${APPLE_ID:-}" ] && [ -n "${APPLE_TEAM_ID:-}" ] && [ -n "${APPLE_APP_SPECIFIC_PASSWORD:-}" ]; then
  echo
  echo "==> Notarizing DMG (this may take several minutes)..."
  xcrun notarytool submit "$DMG" \
    --apple-id "$APPLE_ID" \
    --team-id "$APPLE_TEAM_ID" \
    --password "$APPLE_APP_SPECIFIC_PASSWORD" \
    --wait

  echo "==> Stapling notarization ticket..."
  xcrun stapler staple "$DMG"
  if [ -n "$APP" ]; then
    xcrun stapler staple "$APP" 2>/dev/null || true
  fi

  echo "==> Notarization complete."
  echo "    Verify: spctl -a -vv -t install \"$DMG\""
else
  echo
  echo "Notarization skipped (set APPLE_ID, APPLE_TEAM_ID, APPLE_APP_SPECIFIC_PASSWORD to enable)."
  if [ -z "${APPLE_SIGNING_IDENTITY:-}" ] && [ "${SIGN_ADHOC:-}" != "1" ]; then
    echo "Unsigned build: Gatekeeper will block other Macs until you sign + notarize."
  fi
fi

echo
echo "Lawyer install path: open DMG → drag App to Applications → double-click → fill API Key."
