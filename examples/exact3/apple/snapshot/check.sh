#!/usr/bin/env bash
set -eu
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-snapshot"
if [ "${1:-}" = native ]; then export TMPDIR="$CARGO_TARGET_DIR/apple-snapshot-native"; fi
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 oracle/check.py "$@"
