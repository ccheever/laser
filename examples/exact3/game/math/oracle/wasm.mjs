import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {exports: w} = new WebAssembly.Instance(new WebAssembly.Module(readFileSync('math.wasm')));
const base = w.memory.grow(1) * 65536;
const mem = new Uint32Array(w.memory.buffer, base);
const buf = readFileSync('cases.bin');
const cases = new Uint32Array(buf.buffer, buf.byteOffset, buf.length/4);
let count=0;
for (let p=0; p<cases.length; count++) {
    const size=cases[p++], n=cases[p++];
    mem.set([base+32,size,base+2048,256,0xffffffff]);
    mem.set(cases.subarray(p,p+size),8);
    mem.fill(0xdeadbeef,512,768);
    p+=size;
    assert.equal(w.laser_gm_probe(base,base+8,base+16),0);
    assert.equal(mem[4],n);
    for (let i=0;i<256;i++) {
        assert.equal(mem[512+i], i<n ? cases[p+i] : 0xdeadbeef, `case ${count} word ${i}`);
    }
    p+=n;
}
console.log('wasm', count, 'cases');
