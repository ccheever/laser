const fs = require("node:fs");
const assert = require("node:assert/strict");
const suite = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(suite).filter(k => k.startsWith("laser_test_cl_anatomy_") || k.startsWith("laser_test_sc_"));
assert.equal(tests.length, Number(process.argv[2]));
// Reserve a host page for the result. A guest arena can grow memory,
// detaching previous JS views even when the result address is unchanged.
const ptr = suite.memory.grow(1) * 65536;
for (const name of tests) {
  new Uint8Array(suite.memory.buffer)[ptr] = 0;
  assert.equal(suite[name](ptr), 0, name);
  assert.equal(new Uint8Array(suite.memory.buffer)[ptr], 1, name);
}
console.log(tests.length, "wasm tests passed");
