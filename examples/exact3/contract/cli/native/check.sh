#!/usr/bin/env bash
set -eu
if [ -n "${LANE_ROOT:-}" ] && [ -f "$LANE_ROOT/lane-env.sh" ]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export CARGO_PROFILE_RELEASE_LTO=false TMPDIR="$CARGO_TARGET_DIR/cli-native"
mkdir -p "$TMPDIR"
exec python3 -u oracle/check.py "$@"
