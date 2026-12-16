#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/apple-unit-$(basename "$PWD")"
mkdir -p "$TMPDIR"
if [[ ${1:-} == bench ]]; then
    python3 -B ../oracle/group.py build
    exec python3 -B oracle/bench.py
fi
exec python3 -B ../oracle/group.py "$@"
