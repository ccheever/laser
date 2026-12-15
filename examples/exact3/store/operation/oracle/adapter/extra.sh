#!/bin/bash
set -eu
cd "$(dirname "$0")/../.."
python3 oracle/adapter/negative.py
reference=$(find "$CARGO_TARGET_DIR/release" -name 'libexact_operation-*.rlib' | head -1)
rustc=$(cd "$R" && rustup which rustc)
for mode in reference adapter; do
    lib="$reference"
    if [ "$mode" = adapter ]; then lib="$S/libaudit.rlib"; fi
    "$rustc" --edition 2021 -C lto=thin -O oracle/wide.rs --extern exact_operation="$lib" \
        -C link-arg="$S/operation.o" -o "$S/wide"
    "$S/wide" > "$S/wide-$mode.log" 2> "$S/boundary-$mode.log"
    "$rustc" --edition 2021 --test -O -C lto=thin oracle/adapter/edges.rs --extern exact_operation="$lib" \
        -C link-arg="$S/operation.o" -o "$S/edges"
    "$S/edges" > "$S/edges-$mode.log"
done
cmp "$S/wide-reference.log" "$S/wide-adapter.log"
