#!/bin/bash
set -eu
source /Users/ccheever/k-port/lanes/store-operation/lane-env.sh
cd "$LANE_ROOT/laser/examples/exact3/store/operation"
export S="$LANE_ROOT/scratch" R="$LANE_ROOT/rust/store/operation" TMPDIR="$LANE_ROOT/scratch"
(cd "$R" && cargo test --offline --locked --release -p exact-operation)
rlib=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
cat receipt.lsrk sha256.lsrk tests/*.lsrk > "$S/op.lsrk"
"$LASER" test "$S/op.lsrk" --target=native64 --json
"$LASER" build "$S/op.lsrk" --release --lean --target=native64 --emit-abi "$S/abi"
clang -std=c11 -O3 -ffp-contract=off -c "$S/abi/op.c" -o "$S/op.o"
compare() {
    "$(cd "$R" && rustup which rustc)" --edition 2021 -O -C lto=thin "$1" --extern exact_operation="$rlib" -C link-arg="$S/op.o" -o "$S/compare"
    "$S/compare"
}
compare oracle/hex.rs
