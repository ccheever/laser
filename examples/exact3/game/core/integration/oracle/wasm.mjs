import {readFileSync} from 'node:fs';
import assert from 'node:assert/strict';
const stem=process.argv[2];
const names=Array.from(readFileSync(stem+'.lsrk','utf8').matchAll(/^pub fn (test_gc_integration_\w+)\(/gm),m=>m[1]);
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(stem+'.wasm'));
const addr=k.memory.grow(1)*65536;
assert(names.length);
for(const name of names){
    new Uint8Array(k.memory.buffer)[addr]=0;
    assert.equal(k['laser_'+name](addr),0,name);
    assert.equal(new Uint8Array(k.memory.buffer)[addr],1,name);
}
console.log(names.length);
