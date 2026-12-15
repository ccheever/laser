#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "$LASER" "$LASER_LEAN_CHECK" "$LASER_CACHE_DIR" "$RUST_TREE" "$CARGO_TARGET_DIR"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py "$@"
