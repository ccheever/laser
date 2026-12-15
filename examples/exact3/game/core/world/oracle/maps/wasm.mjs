import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'maps.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
const trace = readFileSync('maps.bin')
k.memory.grow(Math.ceil((trace.length + 32) / 65536))
new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
const v = new DataView(k.memory.buffer)
v.setUint32(ret + 8, ret + 32, true)
v.setUint32(ret + 12, trace.length, true)
assert.equal(k.laser_gc_world_maps_replay(ret + 8, ret), 0)
const mismatch = v.getUint32(ret, true)
if (process.argv[2]) {
  assert.ok(mismatch > 0 && mismatch <= trace.length, 'mutation survived')
  console.log('First divergent map event', (mismatch - 1) / 24)
} else {
  assert.equal(mismatch, 0, 'first divergent map trace offset + 1')
  console.log('Wasm matched the map trace')
}
