#!/usr/bin/env bash
# The calling environment supplies tools, build roots and (for Rust runs) RUST_TREE.
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-}" in
    ""|all|sweep|build|bench) ;;
    *) echo "usage: check.sh [all|sweep|build|bench]" >&2; exit 2 ;;
esac
: "${LASER:?}" "${LASER_LEAN_CHECK:?}" "${LASER_CACHE_DIR:?}" "${CARGO_TARGET_DIR:?}"
mkdir -p "$CARGO_TARGET_DIR" "$LASER_CACHE_DIR"
export CARGO_TARGET_DIR="$(cd "$CARGO_TARGET_DIR" && pwd)"
export LASER_CACHE_DIR="$(cd "$LASER_CACHE_DIR" && pwd)"
export S="$CARGO_TARGET_DIR/scenario-port"
mkdir -p "$S"
export PYTHONDONTWRITEBYTECODE=1 TMPDIR="$S" RUST_TEST_THREADS=2
if [[ ${1:-} != build && ${1:-} != sweep ]]; then
    export R="$(cd "${RUST_TREE:?}/game/scenario" && pwd)"
fi
export NATIVE_CLANG="${NATIVE_CLANG:-$(command -v clang)}"
export WASM_CLANG="${WASM_CLANG:-$(dirname "$(command -v llvm-ar)")/clang}"
if [[ ! -x "$WASM_CLANG" ]]; then export WASM_CLANG="$NATIVE_CLANG"; fi
# Some Linux installations ship only the linker bundled with the toolchain.
if ! command -v wasm-ld >/dev/null && command -v rustc >/dev/null; then
    linker_dir="$(rustc --print target-libdir)/../bin/gcc-ld"
    if [[ -x "$linker_dir/wasm-ld" ]]; then export PATH="$linker_dir:$PATH"; fi
fi
export LASER_WASM_CC="${LASER_WASM_CC:-$PWD/oracle/clang}"
export PATH="$PWD/oracle:$PATH"
if [[ ${1:-} == sweep ]]; then
    if [[ ${SCENARIO_FREEZE_SWEEP:-0} == 1 ]]; then
        python3 oracle/sweep.py
        exec python3 oracle/seed_report.py
    fi
    exec python3 oracle/receipts.py
fi
if [[ ${1:-} == all ]]; then exec python3 oracle/check.py; fi
exec python3 oracle/check.py "$@"
