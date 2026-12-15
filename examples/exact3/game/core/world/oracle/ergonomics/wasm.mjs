import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'wide.wasm'))
const k = instance.exports
const failures = []
const ret = k.__heap_base.value
k.memory.grow(6)
for (const name of ['full', 'short']) {
  const trace = readFileSync(name + '.bin')
  const view = new DataView(k.memory.buffer)
  new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, trace.length, true)
  new BigUint64Array(k.memory.buffer, ret + 512, 43000).fill(0n)
  view.setUint32(ret + 16, ret + 512, true)
  view.setUint32(ret + 20, 43000, true)
  assert.equal(k.laser_gc_wide_case(ret + 8, ret + 16, ret), 0)
  const code = view.getUint32(ret, true)
  if (code) failures.push([name, code])
  else console.log('Wasm matched', name)
}
const callbacks = readFileSync('map_callbacks.bin')
const view = new DataView(k.memory.buffer)
new Uint8Array(k.memory.buffer, ret + 32, callbacks.length).set(callbacks)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, callbacks.length, true)
assert.equal(k.laser_gc_map_callbacks(ret + 8, ret), 0)
const code = view.getUint32(ret, true)
if (code) failures.push(['callbacks', code])
else console.log('Wasm matched callbacks')
if (process.argv[2]) assert.ok(failures.length > 0, 'mutation survived')
else assert.deepEqual(failures, [])
if (failures.length) console.log(failures)
