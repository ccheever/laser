import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const bytes = readFileSync('message.bin')
new Uint8Array(k.memory.buffer, ret + 32, bytes.length).set(bytes)
const view = new DataView(k.memory.buffer)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, bytes.length, true)
assert.equal(k.laser_gc_scratch_messages(ret + 8, ret), 0)
assert.equal(view.getUint32(ret, true), 0)
console.log('Wasm matched', bytes.length, 'message trace bytes')

const busy = readFileSync('busy.bin')
new Uint8Array(k.memory.buffer, ret + 32, busy.length).set(busy)
view.setUint32(ret + 12, busy.length, true)
assert.equal(k.laser_gc_scratch_refusals(ret + 8, ret), 0)
assert.equal(view.getUint32(ret, true), 0)
console.log('Wasm matched', busy.length, 'nested scratch bytes')
