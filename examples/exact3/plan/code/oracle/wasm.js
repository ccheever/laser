const fs = require("node:fs");
const assert = require("node:assert/strict");
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("portable.wasm"))).exports;
const base = api.memory.grow(2) * 65536;
const mem = Buffer.from(api.memory.buffer);
const vectors = fs.readFileSync("steps.bin");
let count = 0;
for (let p = 0; p < vectors.length; ++count) {
    const size = vectors.readUInt32LE(p);
    const at = vectors.readUInt32LE(p + 4);
    const pos = vectors.readUInt32LE(p + 8);
    p += 12;
    mem.writeUInt32LE(base + 128, base);
    mem.writeUInt32LE(size, base + 4);
    mem.writeUInt32LE(base + 32, base + 8);
    mem.writeUInt32LE(6, base + 12);
    mem.fill(255, base + 32, base + 80);
    vectors.copy(mem, base + 128, p, p + size);
    p += size;
    const op = vectors[p++];
    assert.equal(api.laser_plan_code_decode(base, at, base + 8, base + 16), 0);
    assert.equal(mem.readUInt32LE(base + 16), op === 255 ? 15 : 0);
    assert.equal(mem.readBigUInt64LE(base + 32), BigInt(pos));
    if (op === 255) {
        assert.equal(mem.readBigUInt64LE(base + 40), 0xffffffffffffffffn);
    } else {
        assert.equal(mem.readBigUInt64LE(base + 40), BigInt(op));
        assert.deepEqual(mem.subarray(base + 48, base + 80), vectors.subarray(p, p + 32));
        p += 32;
    }
}
console.log(count);
