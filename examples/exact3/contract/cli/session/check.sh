#!/usr/bin/env bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${RUST_TREE:?}" "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}"
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false PYTHONDONTWRITEBYTECODE=1
if [[ "${1:-}" == "--control" ]]; then
    exec python3 -u oracle/adapter/control.py
fi
exec python3 -u oracle/check.py "$@"
