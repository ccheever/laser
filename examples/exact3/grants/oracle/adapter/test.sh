#!/bin/bash
source /Users/ccheever/k-port/lanes/grants/lane-env.sh
set -eu
cd "$LANE_ROOT/laser/examples/exact3/grants"
python3 oracle/adapter/stage.py
cd "$LANE_ROOT/rust"
export RUSTFLAGS="-C link-arg=$LANE_ROOT/scratch/grants.o"
cargo test --offline --locked --release --manifest-path "$LANE_ROOT/scratch/integration/Cargo.toml" --workspace
