#!/bin/bash
source /Users/ccheever/k-port/lanes/plan-values/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/rust"
mkdir -p "$TMPDIR/bin"
ln -sf "$(command -v llvm-ar)" "$TMPDIR/bin/ar"
export PATH="$TMPDIR/bin:$PATH"
export PLAN_RUSTC="$(rustup which rustc)"
exec python3 "$LANE_ROOT/laser/examples/exact3/plan/values/oracle/check.py" "$@"
