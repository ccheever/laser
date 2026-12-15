#!/bin/bash
source /Users/ccheever/k-port/lanes/plan-schema/lane-env.sh
set -euo pipefail
cd "$(dirname "$0")"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
exec python3 oracle/check.py "$@"
