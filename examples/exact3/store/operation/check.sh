#!/bin/bash
set -eu
cd "$(dirname "$0")"
. ./env.sh
: "${RUST_TREE:?set RUST_TREE to the pinned Exact3 checkout}"
export R="$RUST_TREE/store/operation" OP_JOBS="${OP_JOBS:-3}"
python3 oracle/tools.py > "$S/tools.json"
: "${EXACT3_PIN:?set EXACT3_PIN to the reference revision}"
python3 ../../base/refresh.py vendor/base
bash join.sh
clang -std=c11 -O3 -ffp-contract=off -I"$S/gen" "$S/gen/table.c" table.c -o "$S/table"
"$S/table" "$S/types.rs" "$S/generated.rs" < "$R/tables/operation.json" > "$S/constants.lsrk"
cmp constants.lsrk "$S/constants.lsrk"
(cd "$R" && cargo test --offline --locked --release -p exact-operation) > "$S/cargo.log" 2>&1 || { tail -50 "$S/cargo.log"; exit 1; }
(cd "$R" && cargo test --no-run --offline --locked --release -p exact-operation --message-format=json) > "$S/artifacts.jsonl"
rlib=$(python3 oracle/artifacts.py)
export rlib
cmp "$S/operation.rs" "$S/generated.rs"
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
cmp "$S/fixtures.lsrk" oracle/vectors.lsrk
cat "$S/op.lsrk" bridge.lsrk oracle/requests.lsrk oracle/boundaries.lsrk > "$S/focus.lsrk"
cat "$S/focus.lsrk" oracle/vectors.lsrk > "$S/all.lsrk"
cat "$S/focus.lsrk" "$S/wasm_cases.lsrk" > "$S/wasm_focus.lsrk"
"$LASER" test "$S/all.lsrk" --target=native64 --json > "$S/all.json"
"$LASER" build "$S/wasm_focus.lsrk" --target=wasm32 --release --lean -o "$S/all.wasm" > "$S/wasm.log"
node oracle/wasm.js "$S/all.wasm" > "$S/wasm.json"
python3 oracle/batches.py > "$S/full.log"
OP_JOBS=2 python3 oracle/mutate.py > "$S/mutation.log"
python3 oracle/table.py
python3 oracle/codegen.py
bash oracle/adapter/run.sh
python3 oracle/evidence.py
