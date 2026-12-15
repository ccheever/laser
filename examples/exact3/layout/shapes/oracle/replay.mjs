// Each Wasm32 Slice argument points to a pair of 32-bit words.
import fs from "node:fs";
import assert from "node:assert/strict";
const [moduleFile, cases] = process.argv.slice(2);
const { instance: { exports: api } } = await WebAssembly.instantiate(fs.readFileSync(moduleFile));
const base = Number(api.__heap_base.value);
api.memory.grow(64);
const mem = api.memory.buffer;
const view = new DataView(mem);
const result = base + 32;
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_sh_"));
assert(tests.length >= 7);
for (const name of tests) {
    view.setUint8(result, 0);
    assert.equal(api[name](result), 0, name);
    assert.equal(view.getUint8(result), 1, name);
}
let count = 0;
for (const line of fs.readFileSync(cases, "utf8").trimEnd().split("\n")) {
    const [width, top, bottom, rows, points, data, edges, gaps] = JSON.parse(line);
    const cap = 4096;
    let offset = base + 48;
    function slice(slot, type, values) {
        const addr = base + slot * 8;
        view.setUint32(addr, offset, true);
        view.setUint32(addr + 4, values.length, true);
        new type(mem, offset, values.length).set(values);
        offset += Math.ceil(values.length * type.BYTES_PER_ELEMENT / 8) * 8;
        return addr;
    }
    const inputs = [slice(0, Int32Array, rows), slice(1, Int32Array, points), slice(2, Uint8Array, data)];
    for (const [i, y] of [top, bottom].entries()) {
        assert.equal(api.laser_sh_next_band_y(y, ...inputs, result), 0);
        assert.equal(Number(view.getBigInt64(result, true)), edges[i], line);
    }
    const work = base + 24;
    view.setUint32(work, offset, true);
    view.setUint32(work + 4, cap, true);
    view.setBigUint64(offset + 8 * cap, 0x123456789abcdef0n, true);
    assert.equal(api.laser_sh_free_inline_segments(width, top, bottom, ...inputs, work, result), 0);
    assert.equal(Number(view.getBigUint64(result, true)), gaps.length, line);
    assert.equal(view.getBigUint64(offset + 8 * cap, true), 0x123456789abcdef0n);
    for (const [i, [a, b]] of gaps.entries()) {
        assert.equal(view.getUint32(offset + 8 * i + 4, true), a, line);
        assert.equal(view.getUint32(offset + 8 * i, true), b, line);
    }
    count++;
}
console.log(`Wasm passed ${tests.length} tests, ${count} bands, ${count * 2} edges`);
