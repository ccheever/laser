#!/bin/bash
set -eu
cd "$(dirname "$0")"
. ./env.sh
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
export R="$RUST_TREE/store/operation" OP_JOBS="${OP_JOBS:-3}"
export K_PIN="${K_PIN:-dc92ac9bdf9c69cb80b57c2959c232341494323a}"
export EXACT3_PIN="${EXACT3_PIN:-fa6a2bcc0b306238fad4d17cdbe4ac981bf4fb3f}"
bash join.sh
clang -std=c11 -O3 -ffp-contract=off -I"$S/gen" "$S/gen/table.c" table.c -o "$S/table"
"$S/table" "$S/types.rs" < "$R/tables/operation.json" > "$S/constants.lsrk"
cmp constants.lsrk "$S/constants.lsrk"
(cd "$R" && cargo test --offline --locked --release -p exact-operation) > "$S/cargo.log" 2>&1 || { tail -50 "$S/cargo.log"; exit 1; }
rlib=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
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
cat "$S/op.lsrk" bridge.lsrk oracle/requests.lsrk oracle/boundaries.lsrk "$S/fixtures.lsrk" > "$S/all.lsrk"
"$LASER" test "$S/all.lsrk" --target=native64 --json > "$S/all.json"
"$LASER" build "$S/all.lsrk" --target=wasm32 --release --lean -o "$S/all.wasm" > "$S/wasm.log"
node oracle/wasm.js "$S/all.wasm" > "$S/wasm.json"
python3 oracle/batches.py > "$S/full.log"
python3 oracle/mutate.py > "$S/mutation.log"
python3 oracle/table.py
bash oracle/adapter/run.sh
python3 oracle/evidence.py
