#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
export TMPDIR="$CARGO_TARGET_DIR/contract-types-proof" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
if [[ ${1:-} == audit ]]; then exec python3 -u oracle/audit.py; fi
exec python3 -u oracle/run.py "$@"
