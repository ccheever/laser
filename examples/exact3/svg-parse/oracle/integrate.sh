#!/usr/bin/env bash
source /home/ccheever/k-port/lanes/svg-parse/lane-env.sh
set -euo pipefail
export D="$LANE_ROOT/scratch" R="$LANE_ROOT/rust" TMPDIR="$LANE_ROOT/scratch"
cd "$LANE_ROOT/laser/examples/exact3/svg-parse"
python3 oracle/adapter/overlay.py
cd "$D/integration"
export CARGO_TARGET_DIR="$D/integration-target"
cargo test --locked --offline --release --no-fail-fast -p exact-svg-parse -p exact-kernel-style
