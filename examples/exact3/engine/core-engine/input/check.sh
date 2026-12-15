#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then source "$LANE_ROOT/lane-env.sh"; export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/ce-input" RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
mkdir -p "$TMPDIR"
python3 -B oracle/check.py "$@"
if [[ $# == 0 || $1 == record ]]; then
    python3 -B oracle/receiver.py
fi
