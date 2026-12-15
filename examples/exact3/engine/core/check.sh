#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/engine-core-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
mkdir -p "$TMPDIR"
cd "$LANE_ROOT/laser/examples/exact3/engine/core"
if [[ $# == 1 && $1 == bench ]]; then
    echo "sticky-window-1024"
    exec bash oracle/bench.sh
fi
if [[ $# != 0 ]]; then echo "usage: ./check.sh [bench]" >&2; exit 2; fi
exec python3 oracle/check.py
