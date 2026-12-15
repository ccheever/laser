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
// Read f64 fields from linear memory before JavaScript can canonicalize them.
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
        if (bits !== word(j + 3)) throw Error(`raw ABI mismatch ${raw} field ${j}: ${bits.toString(16)} != ${word(j + 3).toString(16)}`);
    }
    ++raw;
}
if (raw !== 29) throw Error("Unexpected raw row count " + raw);
console.log("Matched raw ABI triples", raw);
