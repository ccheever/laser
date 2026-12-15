import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync('history.wasm'))
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
let count = 0
for (const line of readFileSync('vectors.txt', 'utf8').trim().split('\n')) {
  const [op, n, expected] = line.split(' ')
  if (op !== 'physics') continue
  assert.equal(k.laser_gc_physics_baseline(Number(n), ret), 0)
  assert.equal(view.getBigUint64(ret, true), BigInt(expected))
  count++
}
assert(count > 0)
console.log(count)
