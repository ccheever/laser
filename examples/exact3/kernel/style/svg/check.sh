#!/bin/bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -z ${LASER:-} ]]; then source "$LANE_ROOT/lane-env.sh"; fi
cd "$(dirname "$0")/.."
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B svg/oracle/run.py --joined
fi
export KS_GROUP=svg
if [[ ${1:-} == bench ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export RUST_TREE="${RUST_TREE:-$EXACT3_BASE}"
    export CARGO_TARGET_DIR="$CARGO_TARGET_DIR/svg-bench"
    export TMPDIR="$CARGO_TARGET_DIR/tmp"
    mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
    exec python3 -B svg/oracle/bench.py bench
fi
exec ./check.sh "$@"
