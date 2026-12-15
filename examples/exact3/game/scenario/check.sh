#!/bin/bash
# A sourced lane provides defaults. A standalone checkout supplies all five
# environment variables directly and can run "build" without the Rust tree.
if [[ -n ${LANE_ROOT:-} && -r "$LANE_ROOT/lane-env.sh" ]]; then
    source "$LANE_ROOT/lane-env.sh"
    export RUST_TREE="${RUST_TREE:-$LANE_ROOT/rust}"
fi
set -euo pipefail
cd "$(dirname "$0")"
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
export PATH="$PWD/oracle:$PATH"
if [[ ${1:-} == all ]]; then
    python3 oracle/check.py
fi
if [[ ${1:-} == sweep || ${1:-} == all ]]; then
    python3 oracle/sweep.py
    exec python3 oracle/seed_report.py
fi
exec python3 oracle/check.py "$@"
