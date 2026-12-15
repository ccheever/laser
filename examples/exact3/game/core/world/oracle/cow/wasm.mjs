import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
const trace = readFileSync('cow.bin')
const words = 8192 * 20 + 128
const bytes = 4 * words
k.memory.grow(Math.ceil((trace.length + 32 + bytes) / 65536))
const mem = new Uint8Array(k.memory.buffer, ret + 32, bytes)
mem.fill(0x5a)
new Uint8Array(k.memory.buffer, ret + 32 + bytes, trace.length).set(trace)
const v = new DataView(k.memory.buffer)
v.setUint32(ret + 8, ret + 32, true)
v.setUint32(ret + 12, words, true)
v.setUint32(ret + 16, ret + 32 + bytes, true)
v.setUint32(ret + 20, trace.length, true)
assert.equal(k.laser_gc_cow_replay(ret + 8, ret + 16, ret), 0)
assert.equal(v.getUint32(ret, true), 0, 'first divergent copy trace offset + 1')
console.log('Wasm matched the full copy trace')
