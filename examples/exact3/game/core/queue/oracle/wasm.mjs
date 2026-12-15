import {readFileSync} from "node:fs"
import {strict as assert} from "node:assert"
const {instance}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(1)
const bytes=Buffer.from(k.memory.buffer)
let tested=0
for(const [name,fn] of Object.entries(k)){
    if(!name.startsWith("laser_test_gc_queue_")) continue
    bytes[ret]=0
    assert.equal(fn(ret),0,name)
    assert.equal(bytes[ret],1,name)
    ++tested
}
assert.equal(tested,Number(process.argv[3]))
console.log("Wasm tests passed",tested)
