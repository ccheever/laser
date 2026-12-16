#!/usr/bin/env bash
set -euo pipefail
src=$(cd "$(dirname "$BASH_SOURCE")" && pwd)
mkdir -p "$CARGO_TARGET_DIR/contract-syntax"
work=$(mktemp -d "$CARGO_TARGET_DIR/contract-syntax/expanded.XXXXXXXX")
cd "$work"
cp "$src"/{expanded,document,calls}.lsrk .
sed -n '/^const CS_HOST_COMMANDS:/s/CS_HOST_COMMANDS/CS_CALL_HOSTS/p' "$src/../lex/grammar_table.lsrk" >hosts.txt
grep '^const CS_CALL_HOSTS:' calls.lsrk | cmp - hosts.txt
python3 -B "$src/expanded_vectors.py"
"$LASER" test expanded_tests.lsrk
"$LASER" build expanded_tests.lsrk --release --lean --target=native64 --emit-abi "$work/abi" --static-lib "$work/libexpanded.a"
"$LASER" build expanded_tests.lsrk --release --lean --target=wasm32 --wasm-export laser_cs_probe_expanded
node <<'JS'
const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("expanded_tests.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1)*65536
for(let i=0;i<5;i++) {
  assert.equal(api.laser_cs_probe_expanded(i,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],42,"mode "+i)
}
console.log("5 Wasm expansion handle, scope and ambiguous call checks matched")
JS
