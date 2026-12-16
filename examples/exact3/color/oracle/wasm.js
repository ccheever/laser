const fs = require("node:fs");
const moduleBytes = fs.readFileSync(process.argv[2]);
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports;
const ptr = api.memory.grow(1) * 65536;
const byte = new Uint8Array(api.memory.buffer, ptr, 1);
let count = 0;
for (const [name, run] of Object.entries(api)) {
    if (!name.startsWith("laser_test_color_")) continue;
    byte[0] = 0;
    const status = run(ptr);
    if (status || byte[0] !== 1) throw Error(name + " status " + status);
    ++count;
}
if (count !== Number(process.argv[3])) throw Error("Unexpected test count " + count);
console.log("Wasm32 passed", count);
// Compare the NaN class and retain every bit of other results.
const comparable = bits => (bits & 0x7fffffffffffffffn) > 0x7ff0000000000000n
    ? 0x7ff8000000000000n : bits;
const vectors = fs.readFileSync(process.argv[4]);
const result = new DataView(api.memory.buffer, ptr, 24);
let raw = 0;
for (let i = 0; i < vectors.length; ) {
    const length = vectors.readUInt32LE(i);
    const row = vectors.subarray(i + 4, i + 4 + length);
    i += 4 + length;
    if (row[0] !== 27) continue;
    const word = j => row.readBigUInt64LE(5 + j * 8);
    const status = api.laser_color_observe(row.readUInt32LE(1), word(0), word(1), word(2), ptr);
    if (status) throw Error("raw ABI call failed " + status);
    for (let j = 0; j < 3; ++j) {
        const bits = result.getBigUint64(j * 8, true);
        if (comparable(bits) !== comparable(word(j + 3))) throw Error(`raw ABI mismatch ${raw} field ${j}: ${bits.toString(16)} != ${word(j + 3).toString(16)}`);
    }
    ++raw;
}
if (raw !== 29) throw Error("Unexpected raw row count " + raw);
console.log("Matched raw ABI triples", raw);
// Exercise the exported K contracts themselves, including the first
// invalid space. Input and output storage must not overlap.
let boundary = 0;
const out = ptr + 128;
for (const tag of [17, 18, 19, 0xffffffff]) {
    const expected = tag < 18 ? 0 : 4;
    for (const convert of [api.laser_color_to_linear_srgb, api.laser_color_from_linear_srgb]) {
        if (convert(tag, ptr, out) !== expected) throw Error("bad space guard " + tag);
        ++boundary;
    }
    if (api.laser_color_new(tag, ptr, 1, out) !== expected) throw Error("bad constructor guard");
    ++boundary;
}
for (const method of [3, 4]) {
    if (api.laser_color_hue(0, 1, method, 1, out) !== (method === 3 ? 0 : 4))
        throw Error("bad hue guard");
    ++boundary;
}
console.log("Matched", boundary, "ABI boundary calls");
