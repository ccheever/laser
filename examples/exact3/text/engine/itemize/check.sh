#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/itemize"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-itemize"
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ "${1:-}" == bench ]]; then exec python3 oracle/bench.py; fi
if [[ "${1:-}" == sweep ]]; then exec python3 oracle/sweep.py run; fi
if [[ $# -gt 0 ]]; then exec python3 ../oracle/section.py itemize "$@"; fi
exec python3 oracle/check.py
