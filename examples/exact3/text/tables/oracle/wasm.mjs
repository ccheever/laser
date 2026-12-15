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
assert.equal(k.laser_tt_total_table_bytes(dst), 0);
assert.equal(view.getBigUint64(dst, true), stream.readBigUInt64LE(pos * 4));
pos += 2;
function flag(fn, cp) {
    assert.equal(fn(cp, dst), 0);
    assert.equal(view.getUint8(dst), next());
}
let count = 0;
while (pos * 4 < stream.length) {
    const cp = next();
    flag(k.laser_tt_is_scalar, cp);
    compare(k.laser_tt_east_asian_width, cp);
    compare(k.laser_tt_line_break_class, cp);
    compare(k.laser_tt_bidi_class, cp);
    compare(k.laser_tt_bidi_bracket, cp);
    compare(k.laser_tt_bidi_mirroring_glyph, cp);
    compare(k.laser_tt_grapheme_break_class, cp);
    compare(k.laser_tt_indic_conjunct_break, cp);
    flag(k.laser_tt_is_unassigned_cn, cp);
    flag(k.laser_tt_is_pi_or_pf, cp);
    flag(k.laser_tt_is_mn_or_mc, cp);
    flag(k.laser_tt_is_extended_pictographic, cp);
    compare(k.laser_tt_script, cp);
    compare(k.laser_tt_script_extensions_len, cp);
    const len = view.getUint32(dst, true);
    for (let i = 0; i <= len; i++) compare(k.laser_tt_script_extension, cp, i);
    count++;
}
assert.equal(count, 1124203);
console.log('wasm32 matched', count, 'inputs');
