#!/usr/bin/env bash
set -eu
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
if [[ -z ${LANE_ROOT:-} ]]; then
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
    if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
        export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/transforms.XXXXXXXX")"
    fi
    export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
fi
: "${LASER:?}" "${LASER_CACHE_DIR:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${RUST_TREE:?}"
if [[ ${1:-} == bench ]]; then exec python3 -B "$(dirname "$0")/oracle/bench.py"; fi
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
