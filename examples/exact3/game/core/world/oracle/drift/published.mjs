import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'published.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
const trace = readFileSync('published.bin')
k.memory.grow(Math.ceil((trace.length + 32) / 65536))
const view = new DataView(k.memory.buffer)
new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, trace.length, true)
assert.equal(k.laser_gc_drift_publish(ret + 8, ret), 0)
const code = view.getUint32(ret, true)
if (process.argv[2]) assert.notEqual(code, 0, 'mutation survived')
else assert.equal(code, 0, 'publication mismatch')
console.log('Drift publication result', code)
