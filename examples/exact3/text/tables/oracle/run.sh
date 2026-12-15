#!/bin/bash
set -eu
src="$TT_ROOT"
cd "$TMPDIR"
bash "$src/oracle/record.sh"
bash "$src/oracle/library.sh"
cat tables.lsrk "$src/gen_names.lsrk" "$src/vendor/base/text.lsrk" "$src/ucd.lsrk" > ucd.lsrk
cat ucd.lsrk "$src/tests.lsrk" > tests.lsrk
python3 "$src/oracle/replay.py"
python3 "$src/oracle/three.py"
python3 "$src/oracle/mutate.py"
clang -std=c11 -O3 -ffp-contract=off -c native/tables.c -o tables.o
rustc --cfg native -O --edition=2021 -C panic=abort -C codegen-units=1 -C lto=thin \
    --extern exact_text_tables="$CARGO_TARGET_DIR/release/libexact_text_tables.rlib" \
    -C link-arg=tables.o "$src/oracle/check.rs" -o check
./check
cmp expected.bin checked.bin
node "$src/oracle/wasm.mjs"
bash "$src/oracle/ucd.sh"
python3 "$src/oracle/regenerate.py"
python3 "$src/oracle/corrupt.py"
