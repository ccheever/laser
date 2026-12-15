import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(2)
const view = new DataView(k.memory.buffer)
const errors = []
for (const seed of [29, 1, 2, 3, 4, 5]) {
  const data = readFileSync(`seed-${seed}.bin`)
  const n = data.readUInt32LE(0)
  new Uint8Array(k.memory.buffer, ret + 64, data.length).set(data)
  const slices = [ret + 64, data.length, ret + 256, 9 * n + 240, ret + 60000, n, ret + 66400, 2 * n]
  slices.forEach((v, i) => view.setUint32(ret + 8 + 4 * i, v, true))
  assert.equal(k.laser_gc_twin_permuted(ret + 8, ret + 16, ret + 24, ret + 32, ret), 0)
  const result = view.getUint32(ret, true)
  if (result !== 0) errors.push([seed, result])
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm matched 48 Twins visits and 24 paired hashes')
}
