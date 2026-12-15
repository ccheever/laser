#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/tmp"
mkdir -p "$TMPDIR"
if [ "$#" -eq 0 ]; then
    rustc --edition 2021 oracle/debug_table.rs -o "$TMPDIR/validate_debug_table"
    "$TMPDIR/validate_debug_table"
fi
exec python3 oracle/check.py "$@"
