#!/bin/bash
set -euo pipefail
source "${LANE_ROOT:?}/lane-env.sh"
cd "$LANE_ROOT/laser/examples/exact3/text/typeset"
source oracle/env.sh typeset
src=$PWD
bash oracle/workspace.sh typeset | tee "$d/reference.log"
mkdir -p "$d/src/adapter"
cp oracle/adapter/*.rs "$d/src/adapter/"
cp oracle/memory.rs "$d/src/"
if [ "${1:-}" = bench ]; then
    python3 oracle/join.py "$d/typeset.lsrk"
else
    rustc -O --edition 2021 oracle/unicode.rs -o "$d/unicode"
    "$d/unicode" > "$d/printable.lsrk"
    cmp printable.lsrk "$d/printable.lsrk"
    bash oracle/prepare.sh
    cd "$d"
    gzip -dc "$src/oracle/vectors.bin.gz" | cmp - vectors.bin
    gzip -dc "$src/oracle/objects.txt.gz" | cmp - objects.txt
    "$LASER" test replay.lsrk --target=native64 --json | tee replay.log
    for target in native64 wasm32; do
        "$LASER" verify typeset.lsrk --target="$target" --lean > "$target.verify"
        grep "LEAN CHECKED" "$target.verify"
    done
    "$LASER" build replay.lsrk --target=wasm32 --release --lean -o replay.wasm
    node "$src/oracle/wasm.cjs" replay.wasm | tee wasm.log
fi
cd "$d"
"$LASER" build typeset.lsrk --target=native64 --release --lean --emit-abi "$K_ABI" --static-lib "$K_ABI/libtypeset.a" > native.log
rustc --edition 2021 -O --crate-type rlib --crate-name laser_typeset "$K_ABI/typeset.rs" -Lnative="$K_ABI" -lstatic=typeset --out-dir "$K_ABI"
touch src/main.rs
cargo rustc --offline --locked --release --bin typeset-oracle -- --extern laser_typeset="$K_ABI/liblaser_typeset.rlib"
"$CARGO_TARGET_DIR/release/typeset-oracle" "$@" | tee diff.log
if [ "${1:-}" = bench ]; then
    cargo rustc --offline --locked --release --bin typeset-oracle -- --cfg meter -Aunreachable_code --extern laser_typeset="$K_ABI/liblaser_typeset.rlib"
    "$CARGO_TARGET_DIR/release/typeset-oracle" bench
    exit
fi
python3 "$src/oracle/mutate.py" | tee mutations.log
bash "$src/oracle/integrate.sh" | tee integration.log
python3 "$src/oracle/evidence.py" "$src"
