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
if (!process.argv[3] || process.argv[3] === 'tree') {
  for (const op of [0, 1, 2, 3]) {
    for (const [m, row] of [[24, 56], [23, 56], [24, 55], [25, 56], [24, 57]]) {
      new Uint8Array(memory.buffer, p, 768).fill(0)
      new Uint32Array(memory.buffer, p, 5).set([p + 24, m, p + 240, row, 0])
      assert.equal(instance.exports.laser_la_tree_slot_guard(p, p + 8, op, p + 16),
        m >= 24 && (!op || row === 56) ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 5)[4], 0)
    }
  }
}
if (!process.argv[3] || process.argv[3] === 'frames') {
  for (const n of [1, 0]) {
    new Uint32Array(memory.buffer, p, 5).set([p + 16, n, 0, 0, 5])
    assert.equal(instance.exports.laser_la_frame_guard(p, p + 8), n ? 0 : 4)
    assert.equal(new Uint32Array(memory.buffer, p, 5)[4], 5)
  }
}
if (!process.argv[3] || process.argv[3] === 'solvers') {
  for (const mode of [0, 1, 2, 3, 0xffffffff]) {
    new Uint32Array(memory.buffer, p, 1)[0] = 0
    assert.equal(instance.exports.laser_la_solver_guard(mode, p), mode > 2 ? 4 : 0)
    assert.equal(new Uint32Array(memory.buffer, p, 1)[0], mode === 2 ? 1 : 0)
  }
}
if (!process.argv[3] || process.argv[3] === 'styles') {
  for (const op of [0, 1]) {
    for (const n of [24, 23]) {
      new Uint8Array(memory.buffer, p, 224).fill(0)
      new Uint32Array(memory.buffer, p, 3).set([p + 16, n, 0])
      assert.equal(instance.exports.laser_la_style_guard(p, op, p + 8), n === 24 ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 3)[2], 0)
    }
  }
}
if (!process.argv[3] || process.argv[3] === 'factories') {
  for (const [s, k, t] of [[7, 2, 2], [8, 2, 2], [7, 3, 2], [7, 2, 3]]) {
    assert.equal(instance.exports.laser_la_factory_guard(s, k, t, p), s > 7 || k > 2 || t > 2 ? 4 : 0)
  }
}
if (!process.argv[3] || process.argv[3] === 'receipts') {
  for (const op of [0, 1]) {
    for (const n of [24, 25, 26]) {
      new Uint8Array(memory.buffer, p, 240).fill(0)
      new Uint32Array(memory.buffer, p, 3).set([p + 16, n, 0])
      assert.equal(instance.exports.laser_la_diff_guard(p, op, p + 8), n === 25 ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 3)[2], 0)
    }
  }
}
if (!process.argv[3] || process.argv[3] === 'layout_job') {
  for (const n of [1, 0]) {
    new Uint32Array(memory.buffer, p, 5).set([p + 16, n, 0, 0, 100000])
    assert.equal(instance.exports.laser_la_layout_guard(p, p + 8), n ? 0 : 4)
    assert.equal(new Uint32Array(memory.buffer, p, 5)[4], 100000)
  }
}
if (!process.argv[3] || process.argv[3] === 'fields') {
  for (const op of [0, 1, 2]) {
    for (const n of [24, 23]) {
      new Uint8Array(memory.buffer, p, 224).fill(0)
      new Uint32Array(memory.buffer, p, 3).set([p + 16, n, 0])
      assert.equal(instance.exports.laser_la_fields_guard(p, op, p + 8), n === 24 ? 0 : 4)
      assert.equal(new Uint32Array(memory.buffer, p, 3)[2], 0)
    }
  }
}
if (!process.argv[3] || process.argv[3] === 'calculations') {
  new Uint8Array(memory.buffer, p, 80).fill(0)
  for (const n of [0, 1]) {
    new Uint32Array(memory.buffer, p, 3).set([p + 16, n, 0])
    assert.equal(instance.exports.laser_la_calcs_empty(p, p + 8), 0)
    assert.equal(new Uint32Array(memory.buffer, p, 3)[2], n)
  }
}
if (!process.argv[3] || process.argv[3] === 'calc_values') {
  new Uint8Array(memory.buffer, p, 8192).fill(0)
  for (const n of [0, 1, 2, 64, 129, 130]) {
    new Uint32Array(memory.buffer, p, 3).set([p + 16, n, 9])
    assert.equal(instance.exports.laser_la_calcs_program_guard(p, p + 8), 0)
    assert.equal(new Uint32Array(memory.buffer, p, 3)[2], n === 1 ? 0 : 1)
  }
  // Add a 64-node length to a 64-node number. The dimension error
  // precedes the size check even at the largest possible input.
  const program = new Uint32Array(memory.buffer, p + 16, 129 * 10)
  program[0] = (2 << 8) | 5
  program[10] = program[65 * 10] = (63 << 8) | 2
  for (let i = 66; i < 129; i++) program[i * 10] = 1
  new Uint32Array(memory.buffer, p, 3).set([p + 16, 129, 9])
  assert.equal(instance.exports.laser_la_calcs_program_guard(p, p + 8), 0)
  assert.equal(new Uint32Array(memory.buffer, p, 3)[2], 2)
}
