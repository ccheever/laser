#!/bin/bash
set -euo pipefail
if [[ -n "${LANE_ROOT:-}" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
    export TMPDIR="${ENGINE_SCRATCH:-$LANE_ROOT/scratch}/selection"
else
    export TMPDIR="$CARGO_TARGET_DIR/exact-text-selection"
fi
mkdir -p "$TMPDIR"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export RUST_TEST_THREADS=4 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
if [[ "${1:-}" == bench ]]; then exec python3 oracle/bench.py; fi
if [[ $# == 0 || "$1" == full ]]; then
    python3 oracle/check.py
    exec python3 oracle/finish.py
fi
case "$1" in
    test|record|link) exec python3 ../oracle/section.py selection "$1" ;;
    *) echo 'usage: ./check.sh [bench|record|test|link]' >&2; exit 2 ;;
esac
