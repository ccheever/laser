import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(2)
const view = new DataView(k.memory.buffer)
const errors = []
for (const [n, skip] of [[1, 0], [12, 0], [513, 0], [1600, 0], [1, 1], [12, 1]]) {
  const size = n * 9 + 240
  const trace = readFileSync(`${n}-${skip}.bin`)
  new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
  const descriptors = [ret + 32, trace.length, ret + 67000, size]
  descriptors.forEach((v, i) => view.setUint32(ret + 8 + 4 * i, v, true))
  assert.equal(k.laser_gc_twin_readers(ret + 8, ret + 16, ret), 0)
  const result = view.getUint32(ret, true)
  if (result !== skip * 100) errors.push([n, skip, result])
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm matched 160 frames and refused both unmarked runs')
}
