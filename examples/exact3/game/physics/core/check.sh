#!/bin/bash
source /Users/ccheever/k-port/lanes/game-physics-core/lane-env.sh
set -eu
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch" TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
