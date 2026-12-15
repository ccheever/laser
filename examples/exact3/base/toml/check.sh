#!/bin/bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")"
if [ -d "$TMPDIR/cargo/registry" ]; then export CARGO_HOME="$TMPDIR/cargo"; fi
export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
exec python3 -B oracle/run.py "$@"
