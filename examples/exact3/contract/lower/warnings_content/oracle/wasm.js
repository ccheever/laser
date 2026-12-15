const fs = require("node:fs");
const assert = require("node:assert/strict");
const lib = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(lib).filter(name => name.startsWith("laser_test_cl_wc_"));
assert.equal(tests.length, Number(process.argv[2]));
for (const name of tests) {
  const result = lib.memory.buffer.byteLength - 8;
  new Uint8Array(lib.memory.buffer)[result] = 0;
  assert.equal(lib[name](result), 0, name);
  assert.equal(new Uint8Array(lib.memory.buffer)[result], 1, name);
}
console.log(tests.length, "wasm tests passed");
