#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${RUST_TREE:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
exec python3 -u oracle/check.py "$@"
