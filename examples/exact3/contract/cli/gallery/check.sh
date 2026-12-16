#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${RUST_TREE:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_RELEASE_LTO=false CARGO_PROFILE_TEST_DEBUG=0
cd "$(dirname "$0")"
exec python3 -u oracle/check.py "$@"
