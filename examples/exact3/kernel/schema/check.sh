#!/bin/bash
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
set -eu
cd "$(dirname "$0")"
source env.sh
(cd "$R"; cargo build --offline --locked --release -p exact-schema)
cat common.lsrk confirmation.lsrk > "$S/schema.lsrk"
"$LASER" test "$S/schema.lsrk" --target=native64
for target in native64 wasm32; do
  "$LASER" verify "$S/schema.lsrk" --target="$target" --lean --json > "$S/$target.json"
done
"$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/native.log"
head -3 "$S/native.log"
"$(cd "$R"; rustup which rustc)" -Awarnings --edition 2021 -O -Cpanic=abort -Clto=thin oracle/main.rs -L "$S/native" -l static=schema --extern exact_schema="$CARGO_TARGET_DIR/release/libexact_schema.rlib" -L "$CARGO_TARGET_DIR"/release/build/exact-num/*/out -o "$S/oracle"
"$S/oracle"
"$LASER" build "$S/schema.lsrk" --target=wasm32 --lean --release -o "$S/schema.wasm"
node oracle/wasm.js
