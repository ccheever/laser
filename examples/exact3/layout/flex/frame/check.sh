#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")/.."
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/layout-flex" PYTHONPATH=oracle
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR"
ulimit -c 0
case "${1:-check}" in
    check) exec python3 -Bu frame/oracle/check.py ;;
    mutate) exec python3 -Bu oracle/group_audit.py frame ;;
    bench) exec python3 -Bu frame/oracle/bench.py ;;
    profile) exec python3 -Bu frame/oracle/count_calls.py ;;
    tune) exec python3 -Bu frame/oracle/bench.py tune ;;
    *) echo 'usage: ./check.sh [bench|profile|tune|mutate]' >&2; exit 2 ;;
esac
