const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("portable.wasm"))).exports;
const names = Object.keys(api).filter(k => k.startsWith("laser_test_cl_attributes_"));
assert.equal(names.length, Number(process.argv[2]));
const ptr = api.memory.grow(1)*65536;
for (const name of names) {
  new Uint8Array(api.memory.buffer)[ptr]=0;
  assert.equal(api[name](ptr),0,name);
  assert.equal(new Uint8Array(api.memory.buffer)[ptr],1,name);
}
console.log(names.length, "wasm tests passed");
