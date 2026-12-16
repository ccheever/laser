#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
