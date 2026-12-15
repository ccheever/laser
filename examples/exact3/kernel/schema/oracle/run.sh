#!/usr/bin/env bash
set -eu
cd "$(dirname "$0")/.."
source env.sh
bash oracle/record.sh
cmp oracle/vectors.tsv "$S/vectors.tsv"
sc_link_inputs
python3 build/generate.py
cmp rom.lsrk "$S/rom.lsrk"
python3 join.py --replay
"$LASER" test "$S/schema.lsrk" --target=native64
for target in native64 wasm32; do
  "$LASER" verify "$S/schema.lsrk" --target="$target" --lean --json > "$S/$target.json"
done
"$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/native.log"
sc_check_header
head -3 "$S/native.log"
"$(cd "$R"; rustup which rustc)" -Awarnings --edition 2021 -O -Cpanic=abort -Clto=thin oracle/main.rs -L "$S/native" -l static=schema "${sc_deps[@]}" -o "$S/oracle"
"$S/oracle"
"$LASER" build "$S/schema.lsrk" --target=wasm32 --lean --release -o "$S/schema.wasm"
node oracle/wasm.js
