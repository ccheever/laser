#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
src="$LANE_ROOT/laser/examples/exact3/text/tables/oracle"
cd "$TMPDIR"
bash "$src/reference.sh"
rustc -O --edition=2021 -C panic=abort -C codegen-units=1 -C lto=thin \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" \
    "$src/check.rs" -o record
./record
