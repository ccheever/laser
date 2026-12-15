#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
cd "$(dirname "$0")"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/store/operation" TMPDIR="$LANE_ROOT/scratch"
mkdir -p "$S"
export OP_JOBS=3
cat "$KPORT/compiler-pin" > "$S/compiler-pin"
(cd "$R" && cargo test --offline --locked --release -p exact-operation) > "$S/cargo.log" 2>&1 || { tail -50 "$S/cargo.log"; exit 1; }
rlib=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
bash join.sh
"$LASER" build "$S/op.lsrk" --release --lean --target=native64 --emit-abi "$S/abi" > "$S/build"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/op.c" -o "$S/op.o"
compare() {
    "$(cd "$R" && rustup which rustc)" --edition 2021 -O -C lto=thin "$1" --extern exact_operation="$rlib" -C link-arg="$S/op.o" -o "$S/compare"
    "$S/compare"
}
if [ "${1:-}" = bench ]; then
    compare oracle/bench.rs
    exit
fi
compare oracle/hex.rs > "$S/hex.log"
bash oracle/replay.sh > "$S/replog" 2>&1 || { tail -50 "$S/replog"; exit 1; }
cat "$S/op.lsrk" bridge.lsrk oracle/requests.lsrk "$S/fixtures.lsrk" > "$S/all.lsrk"
"$LASER" test "$S/all.lsrk" --target=native64 --json > "$S/all.json"
"$LASER" build "$S/all.lsrk" --target=wasm32 --release --lean -o "$S/all.wasm" > "$S/wasm.log"
node oracle/wasm.js "$S/all.wasm" > "$S/wasm.json"
python3 oracle/batches.py > "$S/full.log"
python3 oracle/mutate.py > "$S/mutation.log"
python3 oracle/table.py
bash oracle/adapter/run.sh
cmp "$KPORT/compiler-pin" "$S/compiler-pin"
python3 oracle/evidence.py
