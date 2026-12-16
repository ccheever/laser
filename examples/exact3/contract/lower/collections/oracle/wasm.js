const fs = require("node:fs");
const assert = require("node:assert/strict");
const suite = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(suite).filter(k => k.startsWith("laser_test_cl_"));
assert.equal(tests.length, Number(process.argv[2]));
// A Plan allocation can grow linear memory and detach the old buffer.
const result = suite.memory.buffer.byteLength - 8;
for (const name of tests) {
  new Uint8Array(suite.memory.buffer)[result] = 0;
  assert.equal(suite[name](result), 0, name);
  assert.equal(new Uint8Array(suite.memory.buffer)[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
