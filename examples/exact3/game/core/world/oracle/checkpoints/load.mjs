import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'reload.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(5)
const view = new DataView(k.memory.buffer)
const errors = []
let checked = 0, comparisons = 0
for (const [duration, n] of [[8, 1], [600, 1], [600, 513], [600, 1600]]) {
  const hashes = readFileSync(`hashes-${duration}-${n}`)
  new Uint8Array(k.memory.buffer, ret + 64, hashes.length).set(hashes)
  for (const tick of [duration / 2, duration]) {
    for (const compact of [false, true]) {
      const file = `save-${duration}-${n}-${tick}${compact ? '' : '.raw'}`
      const saved = readFileSync(file)
      const words = n * 9 + 240
      const descriptors = [ret + 5000, saved.length, ret + 64, hashes.length, ret + 105000, words, ret + 165000, 100000]
      descriptors.forEach((v, i) => view.setUint32(ret + 8 + 4 * i, v, true))
      new Uint8Array(k.memory.buffer, ret + 5000, saved.length).set(saved)
      new Uint32Array(k.memory.buffer, ret + 105000, words).fill(0xffffffff)
      assert.equal(k.laser_gc_twin_reload(ret + 8, ret + 16, ret + 24, ret + 32, ret), 0)
      const code = view.getUint32(ret, true)
      if (code !== 0) errors.push([file, code])
      checked++
      comparisons += duration - tick + 1
    }
  }
}
if (process.argv[2]) {
  assert.ok(errors.length, 'mutation survived')
  console.log(errors)
} else {
  assert.deepEqual(errors, [])
  console.log('Wasm reloaded', checked, 'saves and matched', comparisons, 'hashes')
}
