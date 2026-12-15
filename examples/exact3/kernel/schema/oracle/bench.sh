#!/usr/bin/env bash
set -eu
source env.sh
bash oracle/record.sh
sc_link_inputs
python3 join.py
"$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/bench-build.log"
"$(cd "$R"; rustup which rustc)" -Awarnings --edition 2021 -O -Cpanic=abort -Clto=thin oracle/bench.rs -L "$S/native" -l static=schema "${sc_deps[@]}" -o "$S/bench"
python3 oracle/bench.py
