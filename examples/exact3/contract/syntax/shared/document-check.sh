#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/document.XXXXXXXX")
cd "$work"
cp "$src"/document*.lsrk .
cp "$src"/{locations,writes}.lsrk .
python3 -B "$src/file_vectors.py"
python3 -B "$src/row_vectors.py"
python3 -B "$src/expansion_schema.py" >schema.txt
head -n "$(wc -l <schema.txt)" document.lsrk | cmp - schema.txt
"$LASER" test document_tests.lsrk
"$LASER" build document_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libdocument.a"
"$LASER" build document_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_expr --wasm-export laser_cs_probe_attrs --wasm-export laser_cs_probe_file --wasm-export laser_cs_probe_rows
node "$src/document.js"
