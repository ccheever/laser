#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/markdown/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/markdown"
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
if [[ "$*" == bench ]]; then
    bash oracle/ref.sh
    exec bash oracle/video.sh
fi
exec python3 oracle/run.py
