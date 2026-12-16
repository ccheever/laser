#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${CARGO_TARGET_DIR:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:-.}/rust}"
export TMPDIR="$CARGO_TARGET_DIR/runtime-tmp" CARGO_PROFILE_TEST_DEBUG=0
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
