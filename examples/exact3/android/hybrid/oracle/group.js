const assert = require("node:assert/strict");
const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync("cases.wasm"));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const k = new WebAssembly.Instance(mod).exports;
const slot = k.memory.grow(1) * 65536;
assert.equal(k["laser_test_ah_"+process.argv[2]+"_trace"](slot),0);
assert.equal(new Uint8Array(k.memory.buffer)[slot],1);
if (process.argv[3] === "all") {
  for (const [name, run] of Object.entries(k)) {
    if (!name.startsWith("laser_test_ah_")) continue;
    new Uint8Array(k.memory.buffer)[slot] = 0;
    assert.equal(run(slot), 0, name);
    assert.equal(new Uint8Array(k.memory.buffer)[slot], 1, name);
  }
}
