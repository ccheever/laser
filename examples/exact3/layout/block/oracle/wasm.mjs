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
function run(bytes, words, expected) {
    slice(base, small, 65);
    slice(base + 8, nodes, words);
    slice(base + 16, data, bytes.length);
    new Uint8Array(view.buffer, data, bytes.length).set(bytes);
    new Uint8Array(view.buffer, small, data - small).fill(0xa5);
    view.setUint8(result, 33);
    assert.equal(api.laser_lb_batch(base, base + 8, base + 16, result), 0);
    assert.equal(view.getUint8(result), expected);
}
const fixture = fs.readFileSync(files[0]);
run(fixture, 100, 0);
for (const file of files) run(fs.readFileSync(file), capacity, 1);
console.log("Both traces matched, short store refused");
