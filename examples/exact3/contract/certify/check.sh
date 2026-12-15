#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/tmp"
mkdir -p "$TMPDIR"
case "${1:-}" in
    kmutate) shift; exec python3 -B oracle/kmcheck.py "$@" ;;
    all) python3 -B oracle/kmcheck.py; shift ;;
esac
exec python3 oracle/check.py "$@"
