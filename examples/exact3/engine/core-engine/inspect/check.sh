#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}" PYTHONOPTIMIZE=0 RUST_TEST_THREADS=2 CARGO_NET_OFFLINE=true
export TMPDIR="$CARGO_TARGET_DIR/ce-inspect-check" LEAN_NUM_THREADS=2 CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
exec python3 -B oracle/check.py "$@"
