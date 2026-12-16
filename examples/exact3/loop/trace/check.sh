#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    target="$CARGO_TARGET_DIR"
    cache="$LASER_CACHE_DIR"
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="$target" LASER_CACHE_DIR="$cache"
fi
cd "$(dirname "$0")"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
export TMPDIR="$CARGO_TARGET_DIR/trace/tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
