#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
export PYTHONDONTWRITEBYTECODE=1 RUST_TEST_THREADS=2
work=${ENGINE_SCRATCH:-${CARGO_TARGET_DIR:-}}
if [[ -z "$work" ]]; then work=$(mktemp -d); fi
mkdir -p "$work/paint"
export TMPDIR="$(cd "$work/paint" && pwd -P)"
if [[ ${1:-} == joined ]]; then
    export TMPDIR="$TMPDIR/combined"
    mkdir -p "$TMPDIR"
fi
export CARGO_TARGET_DIR="$TMPDIR/target" CLANG_MODULE_CACHE_PATH="$TMPDIR/clang"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$TMPDIR/cache}"
export K_PIN="${K_PIN:-${LASER_PIN:?Set the Laser compiler pin}}"
if [[ ${1:-} == build ]]; then exec python3 oracle/audit.py build; fi
export RUST_TREE="${RUST_TREE:-${EXACT3_BASE:?Set RUST_TREE to the pinned Exact3 checkout}}"
case "${1:-full}" in
    full) exec python3 oracle/audit.py full ;;
    bench) exec python3 oracle/bench.py ;;
    joined) exec python3 oracle/join.py ;;
    record|test|link) exec python3 ../oracle/section.py paint "$1" ;;
    *) echo 'usage: check.sh [full|build|bench|joined|record|test|link]' >&2; exit 2 ;;
esac
