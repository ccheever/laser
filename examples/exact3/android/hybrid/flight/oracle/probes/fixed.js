const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(require("node:fs").readFileSync("fixed.wasm"));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const k = new WebAssembly.Instance(mod).exports;
const slot = k.memory.grow(1) * 65536;
const tests = Object.keys(k).filter(name => name.startsWith("laser_test_ah_"));
assert.equal(tests.length, Number(process.argv[2]));
for (const name of tests) {
  new Uint8Array(k.memory.buffer)[slot] = 0;
  assert.equal(k[name](slot), 0, name);
  assert.equal(new Uint8Array(k.memory.buffer)[slot], 1, name);
}
