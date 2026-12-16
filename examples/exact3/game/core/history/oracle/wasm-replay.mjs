import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync('tests.wasm'))
const ret = k.__heap_base.value
k.memory.grow(1)
const cases = Object.entries(k).filter(([key]) => key.startsWith('laser_test_gc_history_'))
assert(cases.length > 0)
for (const [name, run] of cases) {
  new DataView(k.memory.buffer).setUint8(ret, 0)
  assert.equal(run(ret), 0, name)
  // Arena growth can detach the pre-call buffer. Keep the address only.
  assert.equal(new DataView(k.memory.buffer).getUint8(ret), 1, name)
}
console.log(cases.length)
