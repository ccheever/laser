import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const bytes = readFileSync('edges.bin')
new Uint8Array(k.memory.buffer, ret + 32, bytes.length).set(bytes)
const view = new DataView(k.memory.buffer)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, bytes.length, true)
assert.equal(k.laser_gc_scratch_edges(ret + 8, ret), 0)
const result = view.getUint32(ret, true)
if (process.argv[2]) {
  assert.notEqual(result, 0)
} else {
  assert.equal(result, 0)
  console.log('Wasm matched', bytes.length, 'scratch boundary bytes')
}
