#!/usr/bin/env bash
set -euo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
cd "$(dirname "${BASH_SOURCE[0]}")"
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    CARGO_TARGET_DIR=$(mktemp -d)
fi
export CARGO_TARGET_DIR
export TMPDIR="$CARGO_TARGET_DIR/rows-check"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/laser-cache}"
export CARGO_PROFILE_RELEASE_LTO=false
if [[ ${1:-} != k-only && ${1:-} != sweep ]]; then
    export RUST_TREE="${RUST_TREE:-${LANE_ROOT:+$LANE_ROOT/rust}}"
    export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE}}"
fi
mkdir -p "$TMPDIR"
exec python3 -B oracle/check.py "$@"
