#!/usr/bin/env bash
set -eu
source env.sh
bash oracle/record.sh
source env.sh
python3 join.py
"$LASER" build "$S/schema.lsrk" --target=native64 --lean --release --emit-abi "$S/native" --static-lib "$S/native/libschema.a" > "$S/bench-build.log"
"$(cd "$R"; rustup which rustc)" -Awarnings --edition 2021 -O -Cpanic=abort -Clto=thin oracle/bench.rs -L "$S/native" -l static=schema --extern exact_schema="$CARGO_TARGET_DIR/release/libexact_schema.rlib" "${sc_deps[@]}" -o "$S/bench"
python3 oracle/bench.py
