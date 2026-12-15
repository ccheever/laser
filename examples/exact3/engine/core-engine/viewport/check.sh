#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1:-} != k ]]; then : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}"; fi
export CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_DEV_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/ce-viewport" RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
if [[ ${1:-} == bench || ${1:-} == k ]]; then
    export TMPDIR="$TMPDIR/$1"
else
    export TMPDIR="$TMPDIR/verify"
fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/run.py "$@"
