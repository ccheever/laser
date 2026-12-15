#!/bin/bash
set -eu
if [[ -n "${LANE_ROOT:-}" && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?set RUST_TREE}}"
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-${TMPDIR:-/tmp}/exact3-modules-$UID}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
cd "$(dirname "$0")"
exec python3 -B ../media/oracle/run.py "$@"
