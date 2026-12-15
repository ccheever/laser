#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
  target=${CARGO_TARGET_DIR:-}
  cache=${LASER_CACHE_DIR:-}
  source "$LANE_ROOT/lane-env.sh"
  export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}" LASER_CACHE_DIR="${cache:-$LASER_CACHE_DIR}"
  export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
cd "$(dirname "$0")"
exec python3 -B oracle/run.py "$@"
