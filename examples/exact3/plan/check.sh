#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/plan-lead/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/rust"
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$LANE_ROOT/laser/examples/exact3/plan/oracle/check.py" "$@"
