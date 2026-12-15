import fs from 'node:fs';
import assert from 'node:assert/strict';

const { instance } = await WebAssembly.instantiate(fs.readFileSync('tables.wasm'));
const k = instance.exports;
const dst = k.memory.grow(1) * 65536;
const view = new DataView(k.memory.buffer);
const stream = fs.readFileSync('expected.bin');
let pos = 0;
const next = () => stream.readUInt32LE((pos++) * 4);
function compare(fn, ...args) {
    assert.equal(fn(...args, dst), 0);
    assert.equal(view.getUint32(dst, true), next());
}
for (let i = 0; i <= 6; i++) compare(k.laser_tt_unicode_version_byte, i);
let count = 0;
while (pos * 4 < stream.length) {
    const cp = next();
    assert.equal(k.laser_tt_is_scalar(cp, dst), 0);
    assert.equal(view.getUint8(dst), next());
    compare(k.laser_tt_east_asian_width, cp);
    compare(k.laser_tt_line_break_class, cp);
    compare(k.laser_tt_bidi_class, cp);
    compare(k.laser_tt_bidi_bracket, cp);
    compare(k.laser_tt_bidi_mirroring_glyph, cp);
    count++;
}
assert.equal(count, 1124123);
console.log('wasm32 matched', count, 'inputs');
