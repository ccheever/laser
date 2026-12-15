#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/store/operation"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/store/operation" TMPDIR="$LANE_ROOT/scratch"
cat "$S/op.lsrk" bridge.lsrk > "$S/operation.lsrk"
"$LASER" build "$S/operation.lsrk" --release --target=native64 --lean --emit-abi "$S/integration" > "$S/integrate.log"
clang -std=c11 -O3 -ffp-contract=off -c "$S/integration/operation.c" -o "$S/operation.o"
ar rcs "$S/liboperation.a" "$S/operation.o"
python3 oracle/adapter/overlay.py
cd "$S/overlay"
cargo test --target-dir "$S/integrated-target" --release --offline --locked -p exact-operation -- --test-threads=1 > "$S/own.log" 2>&1 || { tail -60 "$S/own.log"; exit 1; }
cargo test --target-dir "$S/integrated-target" --offline --locked -p exact-agent-mcp -- --test-threads=1 > "$S/dependent.log" 2>&1 || { tail -60 "$S/dependent.log"; exit 1; }
grep 'test result:' "$S/own.log" "$S/dependent.log"
