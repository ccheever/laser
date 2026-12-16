#!/usr/bin/env bash
set -eu
if [[ -n ${LANE_ROOT:-} ]]; then
    target=${CARGO_TARGET_DIR:-}
    cache=${LASER_CACHE_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR=${target:-$CARGO_TARGET_DIR}
    export LASER_CACHE_DIR=${cache:-$LASER_CACHE_DIR}
    export RUST_TREE=${RUST_TREE:-$LANE_ROOT/rust}
fi
cd "$(dirname "$0")"
if [[ ${1:-} == sweep ]]; then shift; exec python3 -B oracle/sweep.py "$@"; fi
exec python3 -B oracle/check.py "$@"
