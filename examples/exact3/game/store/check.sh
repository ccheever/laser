#!/bin/bash
set -eu
source "${LANE_ROOT:-/Users/ccheever/k-port/lanes/game-store-lead}/lane-env.sh"
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch"
export PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/run.py "$@"
