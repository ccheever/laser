#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
export CARGO_PROFILE_RELEASE_LTO=false
export RUST_TREE="${RUST_TREE-${LANE_ROOT:+$LANE_ROOT/rust}}"
export S="${P2_SCRATCH:-${CARGO_TARGET_DIR:?}/planar}"
if [[ -n "${KMUTATE_ROOT:-}" ]]; then export S="$KMUTATE_ROOT/work"; fi
mkdir -p "$S"
export TMPDIR="$S" PYTHONDONTWRITEBYTECODE=1
if ! command -v wasm-ld >/dev/null; then
    host=$(rustc -vV | sed -n "s/^host: //p")
    export PATH="$PATH:$(rustc --print sysroot)/lib/rustlib/$host/bin/gcc-ld"
fi
major=$(clang -dumpversion | cut -d. -f1)
if ! command -v "wasm-ld-$major" >/dev/null && command -v wasm-ld >/dev/null; then
    mkdir -p "$S/bin"
    ln -sf "$(command -v wasm-ld)" "$S/bin/wasm-ld-$major"
    export PATH="$S/bin:$PATH"
fi
export CARGO_PROFILE_TEST_OPT_LEVEL=3 CARGO_PROFILE_TEST_DEBUG=0
export P2_STOCK_TARGET="${P2_STOCK_TARGET:-$S/stock-target}"
if [[ "${1:-}" == reference ]]; then exec python3 oracle/reference.py; fi
exec python3 oracle/check.py "$@"
