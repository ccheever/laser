#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/store/operation"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/store/operation" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$S/cases" "$S/vectors"
find "$S/cases" "$S/vectors" -type f -delete
python3 oracle/instrument.py
rlib=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
"$(cd "$R" && rustup which rustc)" --test --edition 2021 -O -C lto=thin "$S/checks/main.rs" --extern exact_operation="$rlib" -C link-arg="$S/op.o" -o "$S/replay"
"$S/replay" --test-threads=1
python3 oracle/cases.py
