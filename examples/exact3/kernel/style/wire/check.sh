#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."
if [[ -n ${LANE_ROOT:-} ]]; then export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"; fi
export TMPDIR="$CARGO_TARGET_DIR/ks-tmp" CARGO_PROFILE_RELEASE_LTO=false
mkdir -p "$TMPDIR" "$LASER_CACHE_DIR"
if [[ ${KS_JOINED_CHECK:-} == 1 ]]; then
    exec python3 -B wire/oracle/run.py --joined
fi
exec python3 -B wire/oracle/lane.py "$@"
