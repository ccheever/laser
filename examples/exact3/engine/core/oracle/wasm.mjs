import fs from 'node:fs'
import assert from 'node:assert/strict'

const mod = new WebAssembly.Module(fs.readFileSync('core.wasm'))
const k = new WebAssembly.Instance(mod).exports
const ptr = k.__heap_base.value
k.memory.grow(1)
const data = new DataView(k.memory.buffer)
const cases = fs.readFileSync('bounds.txt', 'utf8').trim().split('\n')
for (const row of cases) {
    const values = row.split(' ').map(Number)
    const expected = values.pop()
    data.setUint32(ptr, 99, true)
    assert.equal(k.laser_core_window_bounds(...values, ptr), 0)
    assert.equal(data.getUint32(ptr, true), expected, row)
}
console.log('wasm bounds', cases.length)
