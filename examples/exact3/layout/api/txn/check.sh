#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f "$LANE_ROOT/lane-env.sh" ]]; then source "$LANE_ROOT/lane-env.sh"; fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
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
