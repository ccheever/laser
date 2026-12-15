#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="$LANE_ROOT/scratch"
else
    : "${RUST_TREE:?Set RUST_TREE to the pinned Exact3 checkout}"
    export TMPDIR="${CARGO_TARGET_DIR:?}/exact-text-check"
fi
if [[ -n "${ENGINE_SCRATCH:-}" ]]; then
    export TMPDIR="$ENGINE_SCRATCH"
    export LASER_CACHE_DIR="$TMPDIR/cache" CARGO_TARGET_DIR="$TMPDIR/target"
fi
mkdir -p "$TMPDIR"
export CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/run.py "$@"
