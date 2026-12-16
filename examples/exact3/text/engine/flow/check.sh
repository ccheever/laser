#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="$LANE_ROOT/scratch/flow"
else
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
    export TMPDIR="${CARGO_TARGET_DIR:?}/exact-text-flow"
fi
if [[ -n "${ENGINE_SCRATCH:-}" ]]; then
    export TMPDIR="$ENGINE_SCRATCH/flow"
    export LASER_CACHE_DIR="$TMPDIR/cache" CARGO_TARGET_DIR="$TMPDIR/target"
fi
mkdir -p "$TMPDIR"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export PYTHONDONTWRITEBYTECODE=1
export RUST_TEST_THREADS=2
cd "$(dirname "$0")"
if [[ $# == 0 ]]; then
    python3 oracle/guards.py
elif [[ $1 == sweep || $1 == recheck ]]; then
    exec python3 "oracle/$1.py" "${@:2}"
fi
exec python3 oracle/check.py "$@"
