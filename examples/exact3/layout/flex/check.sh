#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")"
if [[ -n ${LANE_ROOT:-} && -f $LANE_ROOT/lane-env.sh ]]; then
    source "$LANE_ROOT/lane-env.sh"
fi
set -u
if [[ -z ${RUST_TREE:-} && -n ${LANE_ROOT:-} ]]; then export RUST_TREE="$LANE_ROOT/rust"; fi
export TMPDIR="$CARGO_TARGET_DIR/layout-flex"
export CARGO_NET_OFFLINE=true PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR"
ulimit -c 0
case "${1:-check}" in
    check) exec python3 -Bu oracle/gate.py ;;
    mutate) exec python3 -Bu oracle/audit.py ;;
    bench) exec python3 -Bu oracle/bench.py ;;
    build) python3 -Bu oracle/link.py
           exec python3 -Bu oracle/gate.py build ;;
    *) echo 'usage: ./check.sh [build|bench|mutate]' >&2; exit 2 ;;
esac
