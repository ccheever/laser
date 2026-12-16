const fs = require("node:fs");
const assert = require("node:assert/strict");
const suite = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(suite).filter(k => k.startsWith("laser_test_cl_"));
assert.equal(tests.length, Number(process.argv[2]));
let bytes = new Uint8Array(suite.memory.buffer);
const result = bytes.length - 8;
for (const name of tests) {
  bytes[result] = 0;
  assert.equal(suite[name](result), 0, name);
  // A call may grow linear memory and detach the previous buffer.
  if (bytes.buffer !== suite.memory.buffer) bytes = new Uint8Array(suite.memory.buffer);
  assert.equal(bytes[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
