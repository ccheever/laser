import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const e = instance.exports
const at = e.__heap_base.value
e.memory.grow(1)
// A K arena may grow memory and detach the preceding view.
const result = () => new Uint8Array(e.memory.buffer, at, 1)
let count = 0
for (const [name, run] of Object.entries(e)) {
  if (!name.startsWith('laser_test_la_jobs_')) continue
  result()[0] = 0
  assert.equal(run(at), 0, name)
  assert.equal(result()[0], 1, name)
  count++
}
assert.equal(count, Number(process.argv[3]))
console.log(count)
