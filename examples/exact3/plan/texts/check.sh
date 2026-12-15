#!/bin/bash
source /Users/ccheever/k-port/lanes/plan-texts/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/rust"
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$LANE_ROOT/laser/examples/exact3/plan/texts/oracle/check.py" "$@"
