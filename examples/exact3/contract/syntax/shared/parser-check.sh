#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/parser.XXXXXXXX")
cd "$work"
python3 -B "$src/parser-vendor.py" "$work"
cp "$src/parser_tests.lsrk" "$src/parser.js" .
"$LASER" test parser_tests.lsrk --native-timeout-ms 3600000
"$LASER" build parser_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libparser.a"
"$LASER" build parser_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_parser_probe
node parser.js
