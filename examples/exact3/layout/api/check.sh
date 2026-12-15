#!/usr/bin/env bash
set -eo pipefail
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh && -z ${LASER:-} ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
cd "$(dirname "$0")"
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/layout-api"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR"
ulimit -c 0
case "${1:-check}" in
    check) exec python3 -Bu oracle/gate.py ;;
    build) exec python3 -Bu oracle/groups.py ;;
    bench) exec python3 -Bu oracle/bench.py ;;
    *) echo "usage: ./check.sh [build|bench]" >&2; exit 2 ;;
esac
