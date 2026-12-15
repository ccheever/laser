import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_la_slot_guard } = instance.exports
memory.grow(1)
const p = __heap_base.value
if (!process.argv[3] || process.argv[3] === "pages") for (const op of [0, 1, 2]) {
  for (const n of [1, 0]) {
    const args = new Uint32Array(memory.buffer, p, 6)
    args.set([p + 16, n, 0, 0, 42, 0])
    assert.equal(laser_la_slot_guard(p, op, p + 8), n ? 0 : 4)
    const result = new Uint32Array(memory.buffer, p, 6)
    assert.equal(result[2], +(n && op !== 1))
    assert.equal(result[4], n && op === 2 ? 0 : 42)
  }
}
if (!process.argv[3] || process.argv[3] === "cache") {
  for (const write of [0, 1]) {
    for (const [graph, obs] of [[132, 74], [131, 74], [132, 73], [133, 74], [132, 75]]) {
      const args = new Uint32Array(memory.buffer, p, 6)
      args.set([p + 24, graph, p + 1096, obs, 0, 0])
      assert.equal(instance.exports.laser_la_cache_guard(p, p + 8, write, p + 16),
        graph === 132 && obs === 74 ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 5)[4], 0)
    }
  }
}
if (!process.argv[3] || process.argv[3] === 'patches') {
  for (const install of [0, 1]) {
    for (const n of [1, 0]) {
      new Uint32Array(memory.buffer, p, 5).set([p + 16, n, 0, 0, 99])
      assert.equal(instance.exports.laser_la_patch_guard(p, install, p + 8), n ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 5)[4], 99)
    }
  }
}
