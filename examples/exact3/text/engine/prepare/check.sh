#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/prepare"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-prepare"
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ "${1:-}" == bench ]]; then
    export TMPDIR="$TMPDIR/bench" PYTHONPATH="../oracle"
    mkdir -p "$TMPDIR"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    python3 oracle/bench.py
    exec python3 oracle/heap.py
fi
export PYTHONPATH="../oracle"
if [[ "${1:-}" == k ]]; then
    export TMPDIR="$TMPDIR/k" RUST_TREE="$TMPDIR/no-reference"
    mkdir -p "$TMPDIR"
    python3 oracle/k.py
    python3 oracle/tables.py test
    python3 oracle/batch.py widths test
    python3 oracle/batch.py readers test
    for owner in index view schedule; do python3 oracle/owner_check.py "$owner"; done
    exit 0
fi
if [[ "${1:-}" == tables ]]; then shift; exec python3 oracle/tables.py "$@"; fi
if [[ "${1:-}" == widths || "${1:-}" == readers ]]; then exec python3 oracle/batch.py "$@"; fi
if [[ "${1:-}" == sweep ]]; then exec python3 oracle/sweep.py; fi
if [[ "${1:-}" == owner ]]; then shift; exec python3 oracle/owner_check.py "$@"; fi
python3 oracle/check.py "$@"
if [[ "${1:-full}" == full ]]; then python3 oracle/owner_check.py; fi
