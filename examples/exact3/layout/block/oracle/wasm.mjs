import fs from "node:fs";
import assert from "node:assert/strict";

const [module, ...files] = process.argv.slice(2);
const { instance: { exports: api } } = await WebAssembly.instantiate(fs.readFileSync(module));
const base = Number(api.__heap_base.value);
api.memory.grow(64);
const view = new DataView(api.memory.buffer);
const result = base + 24;
const small = base + 32;
const nodes = small + 65 * 8;
const capacity = 8192 * 10;
const data = nodes + capacity * 8;
function slice(slot, offset, length) {
    view.setUint32(slot, offset, true);
    view.setUint32(slot + 4, length, true);
}
function run(bytes, words, expected, smallWords = 65) {
    slice(base, small, smallWords);
    slice(base + 8, nodes, words);
    slice(base + 16, data, bytes.length);
    new Uint8Array(view.buffer, data, bytes.length).set(bytes);
    new Uint8Array(view.buffer, small, data - small).fill(0xa5);
    view.setUint8(result, 33);
    assert.equal(api.laser_lb_batch(base, base + 8, base + 16, result), 0);
    assert.equal(view.getUint8(result), expected);
}
// A single add fits exactly five words. With 17 copies of [0,1),
// the tree uses a 33-node path and keeps 129 further slots in reserve.
function copies(n) {
    const bytes = Buffer.alloc(4 + n * 25);
    bytes.writeUInt32LE(n * 25, 0);
    for (let i = 0; i < n; ++i) {
        const p = 4 + i * 25;
        bytes[p] = 1;
        bytes.writeUInt32LE(1, p + 1);
        bytes.writeUInt32LE(1, p + 13);
        bytes.writeUInt32LE(1, p + 17);
        bytes.writeUInt32LE(Number(i >= 16), p + 21);
    }
    return bytes;
}
run(copies(1), 0, 0, 4);
assert.equal(view.getBigUint64(small, true), 0n);
run(copies(1), 0, 1, 5);
run(copies(17), 1619, 0);
assert.equal(view.getBigUint64(small, true), 16n);
run(copies(17), 1620, 1);
assert.equal(view.getBigUint64(small, true), 0n);
const fixture = fs.readFileSync(files[0]);
run(fixture, capacity, 0, 64);
run(fixture, 100, 0);
for (const file of files) run(fs.readFileSync(file), capacity, 1);
console.log("Both traces matched, both short stores refused");
