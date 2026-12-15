#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1:-} != k && ${1:-} != mutant ]]; then : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}"; fi
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2 LEAN_NUM_THREADS=2
export TMPDIR="$CARGO_TARGET_DIR/ce-routes"
mkdir -p "$TMPDIR"
python3 -B oracle/check.py "$@"
if [[ ${1:-check} == check ]]; then exec python3 -B oracle/batches.py; fi
