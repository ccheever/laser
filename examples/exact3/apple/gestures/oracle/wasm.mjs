import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=Number(k.__heap_base.value)
k.memory.grow(1)
const bytes=new Uint8Array(k.memory.buffer)
const tests=Object.keys(k).filter(x=>x.startsWith('laser_test_gesture_'))
assert.ok(tests.length>0)
for(const test of tests){
    bytes[base]=0
    assert.equal(k[test](base),0,test)
    assert.equal(bytes[base],1,test)
}
console.log(JSON.stringify({passed:tests.length}))
