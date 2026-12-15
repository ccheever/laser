const fs = require("node:fs");
const assert = require("node:assert/strict");
const [path, fixture] = process.argv.slice(2);
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(path))).exports;
const base = api.memory.grow(1) * 65536;
const mem = Buffer.from(api.memory.buffer);
for (const name of Object.keys(api).filter(n => n.startsWith("laser_test_plan_"))) {
    mem[base] = 0;
    assert.equal(api[name](base), 0, name);
    assert.equal(mem[base], 1, name);
}
const cases = fs.readFileSync(fixture);
let n = 0;
for (let i = 0; i < cases.length; ++n) {
    const length = cases.readUInt32LE(i);
    i += 4;
    mem.writeUInt32LE(base + 16, base);
    mem.writeUInt32LE(length, base + 4);
    cases.copy(mem, base + 16, i, i + length);
    i += length;
    mem[base + 8] = 2;
    assert.equal(api.laser_plan_entry_identifier(base, base + 8), 0);
    assert.equal(mem[base + 8], cases[i++], "entry case " + n);
}
console.log("Wasm entry matched", n);
