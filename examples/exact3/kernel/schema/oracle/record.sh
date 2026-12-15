#!/bin/bash
source /Users/ccheever/k-port/lanes/kernel-schema/lane-env.sh
source env.sh
set -eu
(cd "$R"; cargo build --offline --locked --release -p exact-schema)
source env.sh
"$(cd "$R"; rustup which rustc)" --edition 2021 -O -Cpanic=abort -Clto=thin oracle/record.rs --extern exact_schema="$CARGO_TARGET_DIR/release/libexact_schema.rlib" "${sc_deps[@]}" -o "$S/record"
"$S/record" > "$S/vectors.tsv"
wc -l "$S/vectors.tsv"
