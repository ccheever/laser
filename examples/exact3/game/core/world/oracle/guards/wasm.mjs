import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('guards.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
const trace = readFileSync('guards.bin')
k.memory.grow(Math.ceil((trace.length + 32) / 65536))
new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
const v = new DataView(k.memory.buffer)
v.setUint32(ret + 8, ret + 32, true)
v.setUint32(ret + 12, trace.length, true)
assert.equal(k.laser_gc_guards_replay(ret + 8, ret), 0)
assert.equal(v.getUint32(ret, true), 0, 'first divergent guard trace offset + 1')
console.log('Wasm matched the guard trace')
