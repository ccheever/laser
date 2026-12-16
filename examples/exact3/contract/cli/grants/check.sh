#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
if [ "${1:-}" = bench ]; then python3 oracle/base_snapshot.py; fi
if [ "$#" -eq 1 ] && [ "$1" = bench ]; then exec python3 -u oracle/bench.py; fi
exec python3 -u oracle/check.py "$@"
