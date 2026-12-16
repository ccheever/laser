#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
  source "$LANE_ROOT/lane-env.sh"
  export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 CARGO_PROFILE_TEST_DEBUG=0 CARGO_PROFILE_RELEASE_LTO=false
exec python3 -u oracle/check.py "$@"
