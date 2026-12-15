#!/bin/bash
source /home/ccheever/k-port/lanes/loader/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/laser/examples/exact3/loader"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
exec python3 -u oracle/check.py "$@"
