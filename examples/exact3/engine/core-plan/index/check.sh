#!/bin/bash
set -eu
cd "$(dirname "$0")/.."
export CARGO_PROFILE_RELEASE_LTO=false
if [ -z "${RUST_TREE:-}" ]; then
    if [ -n "${LANE_ROOT:-}" ]; then
        export RUST_TREE="$LANE_ROOT/rust"
    else
        export RUST_TREE="${EXACT3_BASE:?set RUST_TREE}"
    fi
fi
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    CARGO_TARGET_DIR=$(mktemp -d "${TMPDIR:-/tmp}/cp-index.XXXXXXXX")
    export CARGO_TARGET_DIR
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
exec python3 -B index/oracle/run.py "$@"
