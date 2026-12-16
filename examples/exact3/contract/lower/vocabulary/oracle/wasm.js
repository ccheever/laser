const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(wasm).filter(name => name.startsWith("laser_test_cl_vocabulary_"));
assert.equal(tests.length, Number(process.argv[2]));
let bytes = new Uint8Array(wasm.memory.buffer);
const result = bytes.length - 8;
for (const name of tests) {
  bytes[result] = 0;
  assert.equal(wasm[name](result), 0, name);
  bytes = new Uint8Array(wasm.memory.buffer);
  assert.equal(bytes[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
