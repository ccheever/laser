const fs = require("node:fs");
const assert = require("node:assert/strict");
const mod = new WebAssembly.Module(fs.readFileSync("fields.wasm"));
assert.deepEqual(WebAssembly.Module.imports(mod), []);
const k = new WebAssembly.Instance(mod).exports;
const base = k.memory.grow(2) * 65536;
const mem = Buffer.from(k.memory.buffer);
const slot = base + 128;
const src = base + 256;
const dst = base + 65536;
const bytes = s => Buffer.from(s === "-" || s === "!" ? "" : s, "hex");

function slice(i, offset, n) {
    const p = base + i * 8;
    mem.writeUInt32LE(offset, p);
    mem.writeUInt32LE(n, p + 4);
    return p;
}

let count = 0;
for (const line of fs.readFileSync(process.argv[2], "utf8").trim().split("\n")) {
    const [tag, ...values] = line.split(" ");
    if (tag === "T") {
        const a = values.map(Number);
        const flags = [0, 1, 2, 3].map(i => (a[4] >> i) & 1);
        assert.equal(k.laser_ah_fields_pack_traits(...a.slice(0,4), ...flags, slot), 0);
        assert.equal(mem.readUInt32LE(slot), a[5]);
        assert.equal(k.laser_ah_fields_unpack_traits(a[6], a[7], slice(0,dst,9), slot), 0);
        assert.equal(mem[slot], 1);
        a.slice(8).forEach((v, i) => assert.equal(mem.readUInt32LE(dst + i*4), v));
    } else if (tag === "U") {
        const data = bytes(values[0]), want = bytes(values[1]);
        data.copy(mem, src);
        mem.fill(90, dst, dst+128);
        assert.equal(k.laser_ah_fields_decode_utf16_strict(
            slice(0, src, data.length), slice(1, dst, 128), slot), 0);
        assert.equal(Number(mem.readBigInt64LE(slot)), values[1] === "!" ? -2 : want.length);
        assert.deepEqual(mem.subarray(dst, dst + want.length), want);
        assert.equal(mem[dst+want.length], 90);
    } else {
        throw Error(tag);
    }
    count++;
}
console.log(count);
