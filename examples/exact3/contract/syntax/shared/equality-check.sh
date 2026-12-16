#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/equality.XXXXXXXX")
cd "$work"
cp "$src"/{equality,document}.lsrk .
python3 -B "$src/equality_vectors.py"
"$LASER" test equality_tests.lsrk
"$LASER" build equality_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libequality.a"
"$LASER" build equality_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_equal
node <<'JS'
const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("equality_tests.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1)*65536
for(let i=0;i<19;i++) {
  assert.equal(api.laser_cs_probe_equal(i,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42,"mode "+i)
}
console.log("19 Wasm cleared-file and expression comparisons matched")
JS
