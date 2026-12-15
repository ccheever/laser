#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ ${1:-check} != build && -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
if [[ ${1:-check} != build ]]; then
    : "${RUST_TREE:?set RUST_TREE to the Exact3 checkout}"
fi
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
case "${1:-check}" in
    check) exec python3 -Bu oracle/run_lengths.py ;;
    build|bench) exec python3 -Bu oracle/run_lengths.py "$1" ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
