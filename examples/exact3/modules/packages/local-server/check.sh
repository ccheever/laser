#!/bin/bash
set -eu
cd "$(dirname "$0")"
if [ -z "${RUST_TREE:-}" ]; then
    if [ -n "${LANE_ROOT:-}" ]; then
        export RUST_TREE="$LANE_ROOT/rust"
    else
        export RUST_TREE="${EXACT3_BASE:?set RUST_TREE or EXACT3_BASE}"
    fi
fi
if [ -z "${CARGO_TARGET_DIR:-}" ]; then
    dir=$(mktemp -d)
    trap 'rm -rf "$dir"' EXIT
    export CARGO_TARGET_DIR="$dir"
fi
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
python3 -B oracle/run.py "$@"
