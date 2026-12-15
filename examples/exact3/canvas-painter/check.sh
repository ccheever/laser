#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export S="$CARGO_TARGET_DIR/canvas-painter-run"
mkdir -p "$S"
export CARGO_PROFILE_RELEASE_LTO=false TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1 CFLAGS=-ffp-contract=off
if [[ "${1:-}" != build ]]; then
    : "${RUST_TREE:?Set RUST_TREE to the Exact3 reference checkout}"
    export R="$(cd "$RUST_TREE" && pwd)"
fi
exec python3 -u oracle/check.py "$@"
