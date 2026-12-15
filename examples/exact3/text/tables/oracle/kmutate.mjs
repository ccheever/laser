import fs from 'node:fs';
import assert from 'node:assert/strict';

const {instance} = await WebAssembly.instantiate(fs.readFileSync('ucd.wasm'));
const k = instance.exports;
const out = k.memory.grow(1) * 65536;
const view = new DataView(k.memory.buffer);
for (const pair of [0x36000, 0x36001, 0x37ffd, 0x37fff, 0x440000, 0x440001, 0xffffffff]) {
    assert.equal(k.laser_tt_probe_pair(pair, out), 4);
}
for (const pair of [0, 0x35fff, 0x38000, 0x43ffff]) {
    assert.equal(k.laser_tt_probe_pair(pair, out), 0);
    assert.equal(view.getUint32(out, true), pair);
}
const tests = Object.keys(k).filter(name => name.startsWith('laser_test_tt_'));
assert.ok(tests.includes('laser_test_tt_vectors_0') && tests.includes('laser_test_tt_metadata'));
for (const name of tests) {
    view.setUint8(out, 0);
    assert.equal(k[name](out), 0, name);
    assert.equal(view.getUint8(out), 1, name);
}
console.log(tests.length, 'K tests passed');
