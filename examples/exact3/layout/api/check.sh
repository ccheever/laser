#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
if [[ -z ${RUST_TREE:-} && -n ${EXACT3_BASE:-} ]]; then export RUST_TREE="$EXACT3_BASE"; fi
if [[ -z ${CARGO_TARGET_DIR:-} ]]; then
    export CARGO_TARGET_DIR="$(mktemp -d "${TMPDIR:-/tmp}/layout-api.XXXXXXXX")"
    echo "Build directory is $CARGO_TARGET_DIR"
fi
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-2}"
export LASER_CACHE_DIR="${LASER_CACHE_DIR:-$CARGO_TARGET_DIR/laser-cache}"
export TMPDIR="$CARGO_TARGET_DIR/layout-api"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
export CARGO_PROFILE_RELEASE_LTO=false
if [[ -z ${BASE_SNAPSHOTS:-} && -d ../../base/snapshot ]]; then
    export BASE_SNAPSHOTS="$(cd ../../base/snapshot && pwd)"
fi
mkdir -p "$TMPDIR"
ulimit -c 0
if [[ -z ${LA_WASM_CLANG:-} ]]; then
    export LA_WASM_CLANG="${LASER_WASM_CC:-clang}"
    export LASER_WASM_CC="$PWD/oracle/wasm-cc.sh"
fi
case "${1:-check}" in
    check) exec python3 -Bu oracle/gate.py ;;
    build) exec python3 -Bu oracle/groups.py ;;
    joined) exec python3 -Bu oracle/groups.py --replay ;;
    bench) python3 -Bu oracle/vendor.py; exec python3 -Bu oracle/bench.py ;;
    *) echo "usage: ./check.sh [build|joined|bench]" >&2; exit 2 ;;
esac
