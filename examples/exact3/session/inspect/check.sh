#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    target="${CARGO_TARGET_DIR:-}"
    source "$LANE_ROOT/lane-env.sh"
    export CARGO_TARGET_DIR="${target:-$CARGO_TARGET_DIR}"
    export TMPDIR="$LANE_ROOT/scratch/tmp"
    mkdir -p "$TMPDIR"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_NET_OFFLINE=true CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
export PYTHONDONTWRITEBYTECODE=1
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
if [[ "${1:-}" == "stock" ]]; then exec python3 -B oracle/stock.py; fi
if [[ "${1:-}" == "joined" ]]; then shift; exec python3 -B oracle/joined.py "$@"; fi
exec python3 -B oracle/run.py "$@"
