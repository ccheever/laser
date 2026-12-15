#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-$(basename "$PWD")"
mkdir -p "$TMPDIR"
exec python3 -B ../oracle/group.py "$@"
