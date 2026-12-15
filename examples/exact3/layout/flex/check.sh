#!/usr/bin/env bash
set -eo pipefail
cd "$(dirname "$0")"
source "${LANE_ROOT:-$(cd ../../../../.. && pwd)}/lane-env.sh"
set -u
export TMPDIR="$LANE_ROOT/scratch/flex"
export CARGO_NET_OFFLINE=true
mkdir -p "$TMPDIR"
ulimit -c 0
case "${1:-check}" in
    check) exec python3 -Bu oracle/gate.py ;;
    bench) exec python3 -Bu oracle/bench.py ;;
    *) echo 'usage: ./check.sh [bench]' >&2; exit 2 ;;
esac
