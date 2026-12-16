// Exercise failed entry preconditions without asking a K caller to violate them.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const moduleBytes = fs.readFileSync("tests.wasm");
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes));
const row = k.memory.grow(1) * 65536;
const state = row + 16;
const out = state + 8;
const area = new Uint8Array(k.memory.buffer, row, 32);
const word = new DataView(k.memory.buffer);
assert.equal(k.laser_rc_registration_new(7n, 0, row), 0);
assert.equal(k.laser_rc_uniform_new(state), 0);
assert.equal(k.laser_rc_registration_set(row, 4, 1, out), 0);
assert.equal(k.laser_rc_registration_has(row, 4, out), 0);
assert.equal(word.getUint8(out), 1);
assert.equal(k.laser_rc_registration_set(row, 0, 1, out), 0);
function refused(call) {
    const original = area.slice();
    assert.equal(call(), 4);
    assert.deepEqual(area, original);
}
refused(() => k.laser_rc_registration_set(row, 5, 1, out));
refused(() => k.laser_rc_registration_has(row, 5, out));
refused(() => k.laser_rc_uniform_publish(state, row, 4294967280, out));
assert.equal(k.laser_rc_uniform_publish(state, row, 4294967279, out), 0);
assert.equal(word.getUint32(out, true), 0xffffffff);
