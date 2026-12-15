#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -eu
cd "$(dirname "$0")"
: "${RUST_TREE:=$LANE_ROOT/rust}"
export RUST_TREE CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/ce-viewport" RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
if [[ ${1:-} == bench ]]; then
    export TMPDIR="$TMPDIR/bench"
else
    export TMPDIR="$TMPDIR/verify"
fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py "$@"
