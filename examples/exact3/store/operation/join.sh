#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/store/operation"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/store/operation" TMPDIR="$LANE_ROOT/scratch"
cat sha256.lsrk schema.lsrk > "$S/table.lsrk"
"$LASER" build "$S/table.lsrk" --lean --release --target=native64 --emit-abi "$S/gen" > "$S/table.log"
clang -std=c11 -O3 -ffp-contract=off -I"$S/gen" "$S/gen/table.c" table.c -o "$S/table"
"$S/table" < "$R/tables/operation.json" > "$S/constants.lsrk"
cat "$S/constants.lsrk" receipt.lsrk sha256.lsrk wire.lsrk form.lsrk snapshot.lsrk evaluate.lsrk agent.lsrk tests/*.lsrk > "$S/op.lsrk"
