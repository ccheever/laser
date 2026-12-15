#!/bin/bash
source /Users/ccheever/k-port/lanes/grants/lane-env.sh
set -eu
export TMPDIR="$LANE_ROOT/scratch" GR_VECTORS="$LANE_ROOT/scratch/inputs.jsonl"
export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX26.5.sdk
cd "$LANE_ROOT/laser/examples/exact3/grants"
python3 oracle/prepare.py
: > "$GR_VECTORS"
cd "$LANE_ROOT/rust"
cargo test --offline --locked --release -p exact-grants
cargo test --offline --locked --release --manifest-path "$TMPDIR/oracle/Cargo.toml" --lib -- --test-threads=1 --nocapture
