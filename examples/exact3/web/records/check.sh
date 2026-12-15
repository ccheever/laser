#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
export PYTHONDONTWRITEBYTECODE=1
export CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/records"
mkdir -p "$TMPDIR"
exec python3 oracle/run.py "$@"
