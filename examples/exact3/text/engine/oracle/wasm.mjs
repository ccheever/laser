import fs from 'node:fs'
import assert from 'node:assert/strict'

const { instance } = await WebAssembly.instantiate(fs.readFileSync('replay.wasm'))
const api = instance.exports
const p = api.memory.grow(1) * 65536
const value = new Uint8Array(api.memory.buffer)
let count = 0
for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith('laser_test_te_')) continue
    value[p] = 0
    assert.equal(test(p), 0, name)
    assert.equal(value[p], 1, name)
    count++
}
assert(count > 0)
console.log(count)
