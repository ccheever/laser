import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'wire.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(5)
const view = new DataView(k.memory.buffer)
const errors = []
let checked = 0, bytes = 0
for (const [duration, n] of [[8, 1], [600, 1], [600, 513], [600, 1600]]) {
  const descriptors = [ret + 64, n * 9 + 240, ret + 60000, 100000, ret + 160000, 100000]
  descriptors.forEach((v, i) => view.setUint32(ret + 16 + 4 * i, v, true))
  for (const tick of [duration / 2, duration]) {
    for (const compact of [false, true]) {
      const file = `save-${duration}-${n}-${tick}${compact ? '' : '.raw'}`
      const want = readFileSync(file)
      assert.equal(k.laser_gc_twin_export(n, tick, +compact, ret + 16, ret + 24, ret + 32, ret), 0)
      const length = view.getUint32(ret + 8, true)
      const got = Buffer.from(k.memory.buffer, ret + 160000, length)
      if (view.getUint32(ret, true) !== 0 || !got.equals(want)) {
        errors.push([file, length, want.length, got.findIndex((v, i) => v !== want[i])])
      }
      checked++
      bytes += length
    }
  }
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm matched', checked, 'saves and', bytes, 'bytes')
}
