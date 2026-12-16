#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
    # Keep the parent check's isolated target and cache when present.
    target=${CARGO_TARGET_DIR:-}
    cache=${LASER_CACHE_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR=${target:-$CARGO_TARGET_DIR}
    export LASER_CACHE_DIR=${cache:-$LASER_CACHE_DIR}
fi
cd "$(dirname "$0")"
export RUST_TREE=${RUST_TREE:-${LANE_ROOT:?set RUST_TREE}/rust}
exec python3 -B oracle/check.py "$@"
