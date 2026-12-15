const fs = require("node:fs");
const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const w = new WebAssembly.Instance(mod).exports;
const tests = Object.keys(w).filter(k => k.startsWith("laser_test_"));
assert(tests.length);
const ptr = w.memory.grow(1) * 65536;
for (const name of tests) {
  new Uint8Array(w.memory.buffer)[ptr] = 0;
  assert.equal(w[name](ptr), 0, name);
  assert.equal(new Uint8Array(w.memory.buffer)[ptr], 1, name);
}
console.log(tests.length);
// ContractViolation is ABI status 4. A changed precondition that admits
// the first invalid argument must fail this negative control.
for (const name of Object.keys(w).filter(k => k.startsWith("laser_reject_"))) {
  assert.equal(w[name](Number(name.split("_")[2]),ptr),4,name);
}
