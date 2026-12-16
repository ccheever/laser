#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/partial.XXXXXXXX")
cd "$work"
cp "$src"/{partial,partial_tests,session,document,diagnostics}.lsrk .
"$LASER" test partial_tests.lsrk
"$LASER" build partial_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libpartial.a"
"$LASER" build partial_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_partial
node <<'JS'
const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("partial_tests.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1)*65536
for(let i=0;i<19;i++) {
  assert.equal(api.laser_cs_probe_partial(i,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42,"mode "+i)
}
console.log("19 Wasm raw and normalized File responses matched")
JS
