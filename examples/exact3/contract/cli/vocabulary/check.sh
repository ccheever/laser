#!/usr/bin/env bash
set -eu
if test -n "${LANE_ROOT:-}" && test -f "$LANE_ROOT/lane-env.sh"; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1
exec python3 -u oracle/check.py "$@"
