#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/plan-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$(dirname "$0")"
exec python3 oracle/check.py
