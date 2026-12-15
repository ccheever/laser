#!/bin/bash
source /home/ccheever/k-port/lanes/loader/lane-env.sh
set -euo pipefail
export TMPDIR="$LANE_ROOT/scratch" PYTHONDONTWRITEBYTECODE=1
cd "$LANE_ROOT/laser/examples/exact3/loader"
python3 oracle/workspace.py
cd "$TMPDIR/integrated"
cargo test --offline --locked --no-fail-fast -p exact-loader -p exact-apple-inputs -- --test-threads=2 "$@"
