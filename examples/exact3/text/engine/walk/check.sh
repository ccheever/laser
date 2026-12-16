#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/walk"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-walk"
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
export PYTHONPATH="$(cd ../oracle && pwd)"
if [[ "${1:-}" == bench ]]; then
    export TMPDIR="$TMPDIR/bench"
    mkdir -p "$TMPDIR"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    exec python3 oracle/baseline.py
fi
exec python3 ../oracle/section.py walk "$@"
