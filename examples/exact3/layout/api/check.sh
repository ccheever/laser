#!/usr/bin/env bash
set -eo pipefail
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/layout-api-lead}/lane-env.sh"
set -u
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch/core"
export CARGO_NET_OFFLINE=true
export PYTHONNOUSERSITE=1
mkdir -p "$TMPDIR"
ulimit -c 0
case "${1:-check}" in
    check) exec python3 -Bu oracle/gate.py ;;
    bench) exec python3 -Bu oracle/bench.py ;;
    *) echo "usage: ./check.sh [bench]" >&2; exit 2 ;;
esac
