const fs = require('node:fs');
const assert = require('node:assert/strict');
const tests = fs.readFileSync('suite.txt', 'utf8').trim().split('\n');
const { memory, laser_cs_fmt_suite: run } =
    new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('suite.wasm'))).exports;
const result = memory.grow(1) * 65536;
for (const [i, name] of tests.entries()) {
    const mem = new Uint8Array(memory.buffer);
    mem[result] = 0;
    assert.equal(run(i, result), 0, 'trap in ' + name);
    assert.equal(mem[result], 1, name);
}
console.log(tests.length, 'Wasm tests passed');
