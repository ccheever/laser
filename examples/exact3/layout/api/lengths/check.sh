#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then
    export RUST_TREE="$LANE_ROOT/rust"
fi
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
case "${1:-check}" in
    check) exec python3 -Bu oracle/run_lengths.py ;;
    build|bench) exec python3 -Bu oracle/run_lengths.py "$1" ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
