#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/layout-grid-lead/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch/" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/check.py "$@"
