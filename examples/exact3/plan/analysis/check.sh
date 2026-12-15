#!/usr/bin/env bash
source "${LANE_ROOT:-/home/ccheever/k-port/lanes/plan-analysis}/lane-env.sh"
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/laser/examples/exact3/plan/analysis"
export PA_RUSTC="$(cd "$LANE_ROOT/rust" && rustup which rustc)"
exec python3 oracle/run.py "$@"
