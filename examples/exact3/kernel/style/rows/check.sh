#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export TMPDIR="$CARGO_TARGET_DIR/rows-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B rows/oracle/run.py --joined
fi
: "${RUST_TREE:=${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
if [[ ${1:-} != bench ]]; then export CARGO_PROFILE_RELEASE_LTO=false; fi
exec python3 -B rows/oracle/check_rows.py "$@"
