import fs from 'node:fs';
import assert from 'node:assert/strict';

const { instance } = await WebAssembly.instantiate(fs.readFileSync('tables.wasm'));
const k = instance.exports;
const dst = k.memory.grow(1) * 65536;
const view = new DataView(k.memory.buffer);
const stream = fs.readFileSync('expected.bin');
let pos = 0;
const next = () => stream.readUInt32LE((pos++) * 4);
let count = 0;
while (pos * 4 < stream.length) {
    const cp = next();
    assert.equal(k.laser_tt_is_scalar(cp, dst), 0);
    assert.equal(view.getUint8(dst), next());
    assert.equal(k.laser_tt_east_asian_width(cp, dst), 0);
    assert.equal(view.getUint32(dst, true), next());
    count++;
}
assert.equal(count, 1124123);
console.log('wasm32 matched', count, 'inputs');
