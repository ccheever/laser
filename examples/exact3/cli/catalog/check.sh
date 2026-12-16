#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
if [ -n "${LANE_ROOT:-}" ]; then
    export XCLI_TEST_TMPDIR="${XCLI_TEST_TMPDIR:-$LANE_ROOT/scratch/tmp}"
fi
export CARGO_PROFILE_RELEASE_LTO=false CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/xcli/tmp"
mkdir -p "$TMPDIR"
exec python3 -B catalog/oracle/check.py "$@"
