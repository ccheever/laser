import fs from 'node:fs'
import assert from 'node:assert/strict'
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("replay.wasm"))).exports
const ptr = k.__heap_base.value
k.memory.grow(1)
let count = 0
for (const name of Object.keys(k).filter(k=>k.startsWith('laser_test_core_'))) {
    const bytes = new Uint8Array(k.memory.buffer)
    bytes[ptr] = 0
    assert.equal(k[name](ptr), 0, name)
    assert.equal(bytes[ptr], 1, name)
    count++
}
assert(count > 0)
console.log(count)
