#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"
case "${1:-check}" in
    check|bench) : "${RUST_TREE:?set RUST_TREE to the pinned Rust checkout}" ;;
esac
unset TXN_TRACE TXN_SKIP TXN_CHANGE
export TMPDIR="$CARGO_TARGET_DIR/txn" CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
if [[ $(uname -s) == Darwin ]]; then export CCC_OVERRIDE_OPTIONS=x-fuse-ld=lld; fi
if [[ -z ${LA_WASM_CLANG:-} ]]; then
    export LA_WASM_CLANG="${LASER_WASM_CC:-clang}"
    export LASER_WASM_CC="$PWD/../oracle/wasm-cc.sh"
fi
ulimit -c 0
python3 -Bu oracle/check.py "$@"
if [[ ${1:-check} == check ]]; then
    python3 -Bu oracle/adapter/vectors.py
fi
