#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    if [[ -d "$LANE_ROOT/scratch/cargo/registry" ]]; then
        export CARGO_HOME="$LANE_ROOT/scratch/cargo"
    fi
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/cl-params.XXXXXXXX")"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/k-cache}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}" "${RUST_TREE:?}"
exec python3 -B "$(dirname "$0")/oracle/check.py" "$@"
