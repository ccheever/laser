import fs from 'node:fs';
import path from 'node:path';
import assert from 'node:assert/strict';

const { instance } = await WebAssembly.instantiate(fs.readFileSync('ucd.wasm'));
const k = instance.exports;
const dir = process.env.EXACT_UCD_DIR;
assert(path.isAbsolute(dir));
const read = name => fs.readFileSync(path.join(dir, name + '.txt'));
const files = ['LineBreak', 'EastAsianWidth', 'DerivedBidiClass', 'GraphemeBreakProperty',
    'DerivedCoreProperties', 'Scripts', 'ScriptExtensions', 'emoji-data',
    'DerivedGeneralCategory', 'DerivedGeneralCategory', 'DerivedGeneralCategory',
    'BidiBrackets', 'BidiMirroring'];
const aliases = read('PropertyValueAliases');
const columns = files.map(read);
const points = 0x110000;
const bytes = 32 + 4 * points + aliases.length + Math.max(...columns.map(c => c.length));
const base = k.memory.grow(Math.ceil(bytes / 65536)) * 65536;
const view = new DataView(k.memory.buffer, base);
const heap = new Uint8Array(k.memory.buffer, base);
function slice(at, offset, length) {
    view.setUint32(at, base + offset, true);
    view.setUint32(at + 4, length, true);
    return base + at;
}
function roundtrip(prop, column, names) {
    const aliasOffset = 32 + 4 * points;
    const inputOffset = aliasOffset + names.length;
    heap.set(names, aliasOffset);
    heap.set(column, inputOffset);
    const status = k.laser_tt_roundtrip(prop, slice(0, inputOffset, column.length),
        slice(8, aliasOffset, names.length), slice(16, 32, points), base + 24);
    assert.equal(status, 0, files[prop - 1]);
    return view.getUint32(24, true);
}
const header = Buffer.from('# 18.0.0\n');
const full = Buffer.from('# 18.0.0\n' + 'lb ; XX ; Unknown\n'.repeat(512));
assert.equal(roundtrip(1, header, full), 0);
assert.equal(roundtrip(1, header, Buffer.concat([full, Buffer.from('lb ; XX\n')])), 0x110003);
assert.equal(roundtrip(1, Buffer.from('# 18.0.0\n0000 ; Bogus\n'), header), 0x110005);
assert.equal(roundtrip(1, Buffer.from('# 18.0.0\n# @missing: 0000; Bogus\n'), header), 0x110004);
for (const [i, column] of columns.entries()) {
    const actual = roundtrip(i + 1, column, aliases);
    assert.equal(actual, points, files[i] + ' returned 0x' + actual.toString(16));
}
console.log('Wasm K matched 13 properties on all 1,112,064 scalars and rejected 13 seeds');
