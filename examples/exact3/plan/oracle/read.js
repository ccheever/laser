const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("read.wasm"))).exports;
const base = api.memory.grow(1025) * 65536;
const mem = Buffer.from(api.memory.buffer);
for (const name of Object.keys(api).filter(n => n.startsWith("laser_test_plan_"))) {
    mem[base] = 0;
    assert.equal(api[name](base), 0, name);
    assert.equal(mem[base], 1, name);
}
const cases = fs.readFileSync("read.bin");
let n = 0;
for (let i = 0; i < cases.length; ++n) {
    const size = cases.readUInt32LE(i);
    const saved = cases.readUInt32LE(i + 4);
    const op = cases.readUInt32LE(i + 8);
    const arg = cases.readUInt32LE(i + 12);
    const sticky = cases.readUInt32LE(i + 16);
    i += 20;
    const dest = base + 256;
    mem.writeUInt32LE(dest, base);
    mem.writeUInt32LE(size, base + 4);
    mem.writeUInt32LE(base + 32, base + 8);
    mem.writeUInt32LE(15, base + 12);
    mem.fill(255, base + 32, base + 152);
    mem[base + 16] = 0;
    cases.copy(mem, dest, i, i + saved);
    if (saved < size) mem.fill(0, dest + saved, dest + size);
    i += saved;
    assert.equal(api.laser_plan_probe_read(base, op, arg, sticky, base + 8, base + 16), 0);
    assert.equal(mem[base + 16], 1);
    assert.deepEqual(mem.subarray(base + 32, base + 152), cases.subarray(i, i + 120), "reader case " + n);
    i += 120;
}
console.log("Wasm reader matched", n);
