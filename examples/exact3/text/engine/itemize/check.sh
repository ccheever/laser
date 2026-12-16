#!/usr/bin/env bash
set -euo pipefail
: "${CARGO_TARGET_DIR:?set CARGO_TARGET_DIR}" "${LASER:?set LASER}"
export TMPDIR="${ENGINE_SCRATCH:-$CARGO_TARGET_DIR}/itemize"
mkdir -p "$TMPDIR"
export TMPDIR="$(cd "$TMPDIR" && pwd -P)"
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export CARGO_PROFILE_RELEASE_LTO=false RUST_TEST_THREADS=2 PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
case "${1:-}" in
    k) unset RUST_TREE; exec python3 oracle/check.py k ;;
    bench) exec python3 oracle/bench.py ;;
    sweep) shift; exec python3 oracle/sample.py "$@" ;;
    "") : "${RUST_TREE:?set RUST_TREE to the pinned Exact3 tree}"
        exec python3 oracle/check.py ;;
    *) echo "usage: ./check.sh [k|bench|sweep]" >&2; exit 2 ;;
esac
