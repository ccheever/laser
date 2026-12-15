#!/usr/bin/env bash
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -euo pipefail
cd "$(dirname "$0")"
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${CARGO_TARGET_DIR:?}" "${LASER_CACHE_DIR:?}"
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:?}/rust}"
export CE_BASE_SNAPSHOTS="${CE_BASE_SNAPSHOTS:-$PWD/../../base/snapshot}"
run_id=${CE_CHECK_RUN:-current}
[[ $run_id =~ ^[a-zA-Z0-9_-]+$ ]] || exit 2
export TMPDIR="$CARGO_TARGET_DIR/core-engine"
if [[ $run_id != current ]]; then export TMPDIR="$TMPDIR/runs/$run_id"; fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/snapshot.py "$@"
