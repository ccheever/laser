const fs = require("node:fs");
const assert = require("node:assert/strict");
const program = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const api = new WebAssembly.Instance(program, {}).exports;
const names = Object.keys(api).filter(s => s.startsWith("laser_test_ses_"));
assert.equal(names.length, Number(process.argv[3]));
// Keep the result cell out of the growable arena.
const ptr = api.memory.grow(1) * 65536;
for (const name of names) {
  new Uint8Array(api.memory.buffer)[ptr] = 0;
  assert.equal(api[name](ptr), 0, name);
  assert.equal(new Uint8Array(api.memory.buffer)[ptr], 1, name);
}
console.log(names.length);
