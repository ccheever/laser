import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync('tests.wasm'))
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
const cases = Object.entries(k).filter(([key]) => key.startsWith('laser_test_gc_history_'))
assert(cases.length > 0)
for (const [name, run] of cases) {
  view.setUint8(ret, 0)
  assert.equal(run(ret), 0, name)
  assert.equal(view.getUint8(ret), 1, name)
}
console.log(cases.length)
