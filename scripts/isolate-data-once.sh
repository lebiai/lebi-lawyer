#!/usr/bin/env bash
# One-shot: run lawyer migration + strip lawyer leftovers from ~/.small-rust-hermes
# by invoking a tiny Rust binary path (hermes-gui init would also do this).
#
# Prefer starting 乐彼AI-超级律师 GUI once (AppState calls maybe_migrate_from_legacy).
# This script only documents the expected dirs after isolation.

set -euo pipefail
echo "After isolation:"
echo "  产品 data  : ~/.lebi-superlawyer  (copied from ~/.lebi-law if present)"
echo "  通用 Hermes : ~/.small-rust-hermes  (lawyer skills/KB removed to _quarantine_lawyer)"
echo "  Override    : HERMES_DATA_DIR=/path"
echo
echo "Run GUI once to execute migration, or:"
echo "  cd code/small-rust-hermes && cargo run -p hermes-gui"
