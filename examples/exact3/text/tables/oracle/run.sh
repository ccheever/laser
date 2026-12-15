#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/text-tables/lane-env.sh
export TMPDIR="$LANE_ROOT/scratch" CLANG_MODULE_CACHE_PATH="$LANE_ROOT/scratch/clang"
src="$LANE_ROOT/laser/examples/exact3/text/tables"
cd "$TMPDIR"
bash "$src/oracle/record.sh"
python3 "$src/assemble.py"
python3 "$src/oracle/replay.py"
python3 "$src/oracle/three.py"
python3 "$src/oracle/mutate.py"
for target in native64 wasm32; do
    "$LASER" verify tables.lsrk --target="$target" --lean --json > "$target.json"
done
"$LASER" build tables.lsrk --lean --target=native64 --release --emit-abi native
"$LASER" build tables.lsrk --lean --target=wasm32 --release -o tables.wasm
clang -std=c11 -O3 -ffp-contract=off -c native/tables.c -o tables.o
rustc --cfg native -O --edition=2021 -C panic=abort -C codegen-units=1 -C lto=thin \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" \
    -C link-arg=tables.o "$src/oracle/check.rs" -o check
./check
cmp expected.bin checked.bin
node "$src/oracle/wasm.mjs"
bash "$src/oracle/ucd.sh"
