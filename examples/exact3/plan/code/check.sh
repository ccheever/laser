#!/bin/bash
source /Users/ccheever/k-port/lanes/plan-code/lane-env.sh
set -euo pipefail
cd "$LANE_ROOT/rust"
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$LANE_ROOT/laser/examples/exact3/plan/code/oracle/check.py" "$@"
