const assert = require("node:assert/strict");
const fs = require("node:fs");
const mod = new WebAssembly.Module(fs.readFileSync("queries.wasm"));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const k = new WebAssembly.Instance(mod).exports;
const slot = k.memory.grow(1) * 65536;
const counts = [0, 0];
for (const [name, run] of Object.entries(k)) {
    if (!name.startsWith("laser_test_ah_")) continue;
    const fault = Number(name.startsWith("laser_test_ah_fault_"));
    new Uint8Array(k.memory.buffer)[slot] = 2;
    assert.equal(run(slot), 0, name);
    assert.equal(new Uint8Array(k.memory.buffer)[slot], 1 - fault, name);
    counts[fault]++;
}
assert.deepEqual(counts, process.argv.slice(2).map(Number));
