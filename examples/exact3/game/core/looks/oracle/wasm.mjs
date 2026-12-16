import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:w}}=await WebAssembly.instantiate(readFileSync("replay.wasm"))
const base=w.memory.grow(1)*65536
const flag=()=>new Uint8Array(w.memory.buffer,base,1)
let checked=0
for(const [name,call] of Object.entries(w)){
    if(!name.startsWith("laser_test_gc_looks_")) continue
    flag()[0]=0
    assert.equal(call(base),0,name)
    assert.equal(flag()[0],1,name)
    checked++
}
assert.equal(checked,Number(process.argv[2]))
console.log(checked,"Wasm replays")
