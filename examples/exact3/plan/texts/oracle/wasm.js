const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("hour.wasm"))).exports;
const base = api.memory.grow(1) * 65536;
const mem = Buffer.from(api.memory.buffer);
const vectors = fs.readFileSync("vectors.bin");
let matched = 0;
for (let pos = 0; pos < vectors.length;) {
    const op = vectors[pos];
    const n = vectors.readUInt32LE(pos + 1);
    const expected = vectors.readUInt32LE(pos + 5 + n);
    if (op === 1) {
        mem.writeUInt32LE(base + 16, base);
        mem.writeUInt32LE(n, base + 4);
        vectors.copy(mem, base + 16, pos + 5, pos + 5 + n);
        mem.writeUInt32LE(99, base + 8);
        assert.equal(api.laser_plan_hour_cycle(base, base + 8), 0);
        assert.equal(mem.readUInt32LE(base + 8), vectors[pos + 9 + n]);
        matched++;
    }
    pos += 9 + n + expected;
}
assert(matched);
console.log("wasm matched", matched);
