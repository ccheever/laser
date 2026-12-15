import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('tests.wasm'))
const k = instance.exports
const addr = k.__heap_base.value
k.memory.grow(1)
let data = new DataView(k.memory.buffer)
const tests = Object.keys(k).filter(name => name.startsWith('laser_test_gc_frames_'))
assert.equal(tests.length, Number(process.argv[2]))
for (const name of tests) {
    data.setUint32(addr, 0, true)
    assert.equal(k[name](addr), 0, name)
    data = new DataView(k.memory.buffer)
    const numeric = /_(?:world|short_sequence|conflict|cancel|capacity)$/.test(name)
    if (numeric) assert.equal(data.getUint32(addr, true), 0, name)
    else assert.equal(data.getUint8(addr), 1, name)
}
console.log(tests.length, 'wasm32 tests passed')
