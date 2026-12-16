const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("parser_tests.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = api.memory.grow(1)*65536
for (let i=0;i<=14;i++) {
  assert.equal(api.laser_cs_parser_probe(i,ptr),0)
  assert.equal(new Uint32Array(api.memory.buffer,ptr,1)[0],i===14?0xffffffff:0,"parser mode "+i)
}
console.log("15 Wasm parser and child requests matched")
