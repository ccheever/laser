#!/bin/bash
source /Users/ccheever/k-port/lanes/engine-core-small/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
python3 oracle/check.py "$@"
