#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
if [[ ${1:-} == bench ]]; then exec python3 -B "$(dirname "$0")/oracle/bench.py"; fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
