#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    inherited_target=${CARGO_TARGET_DIR:-}
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${inherited_target:-$CARGO_TARGET_DIR}"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export PYTHONDONTWRITEBYTECODE=1 CARGO_NET_OFFLINE=true
export TMPDIR="${CARGO_TARGET_DIR:?}/resident-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ "${1:-}" == joined ]]; then exec python3 oracle/join.py; fi
exec python3 oracle/run.py "$@"
