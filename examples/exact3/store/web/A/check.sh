#!/usr/bin/env bash
set -euo pipefail
if [[ -f ${LANE_ROOT:-}/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?}}"
export TMPDIR="$(dirname "$CARGO_TARGET_DIR")/web_a"
mkdir -p "$TMPDIR"
cd "$(dirname "$0")"
exec python3 -B oracle/check.py "$@"
