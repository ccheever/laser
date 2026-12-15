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
let count = 0, retries = 0;
for (const line of fs.readFileSync(cases, "utf8").trimEnd().split("\n")) {
    const [width, top, bottom, rows, points, data, edges, gaps] = JSON.parse(line);
    let cap = 0;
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
    const guard = 0x123456789abcdef0n;
    offset += 8;
    view.setUint32(work, offset, true);
    for (;;) {
        assert(offset + 8 * (cap + 1) <= mem.byteLength, line);
        view.setUint32(work + 4, cap, true);
        view.setBigUint64(offset - 8, guard, true);
        view.setBigUint64(offset + 8 * cap, guard, true);
        assert.equal(api.laser_sh_free_inline_segments(width, top, bottom, ...inputs, work, result), 0);
        assert.equal(view.getBigUint64(offset - 8, true), guard);
        assert.equal(view.getBigUint64(offset + 8 * cap, true), guard);
        const status = view.getUint32(result + 4, true);
        const n = view.getUint32(result, true);
        // Empty queries return before reserving even the final gap word.
        if (width <= 0 || top >= bottom) assert.equal(status, 0, line);
        if (status === 0) {
            assert(n <= cap, line);
            assert.equal(n, gaps.length, line);
            break;
        }
        assert.equal(status, 1, line);
        assert(n > cap, line);
        cap = Math.max(n, 2 * cap);
        retries++;
    }
    for (const [i, [a, b]] of gaps.entries()) {
        assert.equal(view.getUint32(offset + 8 * i + 4, true), a, line);
        assert.equal(view.getUint32(offset + 8 * i, true), b, line);
    }
    count++;
}
console.log(`Wasm passed ${tests.length} tests, ${count} bands, ${count * 2} edges, ${retries} retries`);
