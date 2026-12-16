#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
if [[ ${1:-check} != k ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}"
fi
export TMPDIR="$CARGO_TARGET_DIR/webcontrols" CARGO_PROFILE_RELEASE_LTO=false
export CARGO_PROFILE_TEST_DEBUG=0 RUST_TEST_THREADS=2 CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
