#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:-}}"
export CARGO_PROFILE_RELEASE_LTO=false
export TMPDIR="$CARGO_TARGET_DIR/roles-tmp"
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B roles/oracle/verify.py joined
fi
exec python3 -B roles/oracle/verify.py "$@"
