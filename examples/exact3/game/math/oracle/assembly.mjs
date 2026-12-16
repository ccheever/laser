import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync('assembly.wasm'));
const addr=w.memory.grow(1)*65536;
const bytes=new Uint8Array(w.memory.buffer,addr);
const tests=Object.keys(w).filter(k=>k.startsWith('laser_test_gm_'));
assert.equal(tests.length,5);
for(const test of tests) {
    bytes[0]=0;
    assert.equal(w[test](addr),0,test);
    assert.equal(bytes[0],1,test);
}
// The compiler enforces the public precondition before writing.
new Uint32Array(w.memory.buffer,addr,2).set([addr+64,4095]);
bytes[64]=77;
assert.notEqual(w.laser_gm_shader_set(addr,addr+8),0);
assert.equal(bytes[64],77);
console.log(JSON.stringify({tests:tests.length,short:1}));
