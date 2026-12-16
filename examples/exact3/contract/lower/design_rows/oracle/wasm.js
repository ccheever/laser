const fs = require("node:fs");
const assert = require("node:assert/strict");
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports;
const tests = Object.keys(w).filter(k=>k.startsWith("laser_test_cl_design_rows_"));
assert.equal(tests.length, Number(process.argv[2]));
const end = w.memory.buffer.byteLength - 8;
function replay() {
  for (const name of tests) {
    new Uint8Array(w.memory.buffer)[end] = 0;
    assert.equal(w[name](end), 0, name);
    assert.equal(new Uint8Array(w.memory.buffer)[end], 1, name);
  }
}
// A mutant can restart the scan indefinitely. Bound the fixed wasm
// calls only, leaving compilation and the full check outside this timer.
if (process.env.KMUTATE_ROOT) {
  require("node:vm").runInNewContext("replay()", { replay }, { timeout: 10000 });
} else {
  replay();
}
console.log(tests.length, "wasm tests passed");
