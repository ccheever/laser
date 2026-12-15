import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_la_slot_guard } = instance.exports
memory.grow(1)
const p = __heap_base.value
for (const op of [0, 1, 2]) {
  for (const n of [1, 0]) {
    const args = new Uint32Array(memory.buffer, p, 6)
    args.set([p + 16, n, 0, 0, 42, 0])
    assert.equal(laser_la_slot_guard(p, op, p + 8), n ? 0 : 4)
    const result = new Uint32Array(memory.buffer, p, 6)
    assert.equal(result[2], +(n && op !== 1))
    assert.equal(result[4], n && op === 2 ? 0 : 42)
  }
}
