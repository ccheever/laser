import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(2)
const view = new DataView(k.memory.buffer)
const errors = []
for (const n of [12, 1600]) {
  const size = n * 9 + 240
  for (const [prefix, code] of [['changes', 0], ['skipped', 7]]) {
    const trace = readFileSync(`${prefix}-${n}.bin`)
    new Uint8Array(k.memory.buffer, ret + 64, trace.length).set(trace)
    const descriptors = [ret + 64, trace.length, ret + 256, size, ret + 256 + size * 4, size]
    descriptors.forEach((v, i) => view.setUint32(ret + 8 + 4 * i, v, true))
    assert.equal(k.laser_gc_twin_interrupt(ret + 8, ret + 16, ret + 24, ret), 0)
    const result = view.getUint32(ret, true)
    if (result !== code) errors.push([n, prefix, result])
  }
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm matched watches, skipped events and poison in two layouts')
}
