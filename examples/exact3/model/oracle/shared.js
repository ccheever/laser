'use strict';
const fs = require('node:fs');
const assert = require('node:assert/strict');
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports;
const ret = api.memory.grow(1) * 65536;
const mem = Buffer.from(api.memory.buffer);

function check(name, expected, ...args) {
    mem.writeUInt32LE(0xffffffff, ret);
    assert.equal(api[name](...args, ret), 0, name);
    assert.equal(typeof expected === 'boolean' ? mem[ret] : mem.readUInt32LE(ret), Number(expected), name);
}

const client = fs.readFileSync('shared/tests/client.lsrk', 'utf8');
const tests = Array.from(client.matchAll(/^pub fn (test_shared_\w+)\(/gm), m => 'laser_' + m[1]);
assert.ok(tests.length);
assert.deepEqual(Object.keys(api).filter(k => k.startsWith('laser_test_shared_')).sort(), tests.sort());
for (const name of tests) check(name, true);

const tags = fs.readFileSync('shared/tests/verdicts.tsv', 'utf8').trim().split('\n');
assert.equal(tags.length, 22);
for (const [index, line] of tags.entries()) {
    const [name, tag, delivered] = line.split('\t');
    assert.equal(Number(tag), index);
    check('laser_model_verdict' + name.replace(/[A-Z]/g, '_$&').toLowerCase(), index);
    check('laser_model_verdict_valid', true, index);
    check('laser_model_verdict_delivered', delivered === '1', index);
}
console.log('wasm matched', tests.length, 'shared tests and', tags.length, 'Rust verdicts');
