const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(wasm).filter(name => name.startsWith("laser_test_"));
assert.equal(tests.length, Number(process.argv[2]));
// An arena push may grow linear memory and detach the old view.
const result = wasm.memory.buffer.byteLength - 8;
for (const name of tests) {
  new Uint8Array(wasm.memory.buffer)[result] = 0;
  assert.equal(wasm[name](result), 0, name);
  assert.equal(new Uint8Array(wasm.memory.buffer)[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
