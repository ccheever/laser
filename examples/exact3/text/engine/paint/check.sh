#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/paint"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-paint"
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ ${1:-} == bench ]]; then exec python3 oracle/bench.py; fi
if [[ ${1:-} == joined ]]; then
    export TMPDIR="$TMPDIR/combined"
    mkdir -p "$TMPDIR"
    export CARGO_TARGET_DIR="$TMPDIR/target"
    exec python3 oracle/join.py
fi
if [[ ${1:-full} != full ]]; then exec python3 ../oracle/section.py paint "$@"; fi
trap 'printf "%s\n" "{\"ok\":false}" >evidence.json' ERR
python3 ../oracle/section.py paint
python3 oracle/sweep.py verify
mkdir -p "$TMPDIR/session"
TMPDIR="$TMPDIR/session" python3 oracle/finish.py
