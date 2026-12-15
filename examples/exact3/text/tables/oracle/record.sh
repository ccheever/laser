#!/bin/bash
set -eu
src="$TT_ROOT/oracle"
cd "$TMPDIR"
bash "$src/reference.sh"
rustc -O --edition=2021 -C panic=abort -C codegen-units=1 -C lto=thin \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" \
    "$src/check.rs" -o record
./record
