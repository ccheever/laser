const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("wasm.wasm"))).exports;
const tests = Object.keys(wasm).filter(k => k.startsWith("laser_test_cl_components_"));
assert.equal(tests.length, Number(process.argv[2]));
const result = wasm.memory.grow(1)*65536;
for (const name of tests) {
  new Uint8Array(wasm.memory.buffer)[result] = 0;
  assert.equal(wasm[name](result), 0, name);
  assert.equal(new Uint8Array(wasm.memory.buffer)[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
