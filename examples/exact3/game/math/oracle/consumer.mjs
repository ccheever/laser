// Pass the Rust fixture packets intact to the sibling K consumer.
import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(readFileSync('consumer.wasm')));
const base = k.memory.grow(1) * 65536;
const mem = new Uint32Array(k.memory.buffer, base);
const bytes = new Uint8Array(k.memory.buffer, base);
const tests = ['values', 'arrays', 'shape'];
for (const test of tests) {
    bytes[8] = 0;
    assert.equal(k['laser_test_track_'+test](base+8), 0, test);
    assert.equal(bytes[8], 1, test);
}
const buf = readFileSync(process.argv[2]);
const words = new Uint32Array(buf.buffer, buf.byteOffset, buf.length / 4);
const stride = 2 + 3 + 168;
assert.equal(buf.length % (stride*4), 0);
mem.set([base+16, stride]);
let packets = 0;
for (let p=0; p<words.length; p+=stride) {
    assert.equal(words[p], 3);
    assert.equal(words[p+1], 168);
    mem.set(words.subarray(p, p+stride), 4);
    bytes[8] = 0;
    const status = k.laser_track_packet(base, base+8);
    if (status || bytes[8] !== 1) {
        const input = Array.from(words.subarray(p+2, p+5), x=>x.toString(16));
        throw new Error(`track packet ${packets}, input ${input}, status ${status}`);
    }
    packets++;
}
assert.equal(packets, 103512);
console.log(JSON.stringify({tests: tests.length, packets}));
