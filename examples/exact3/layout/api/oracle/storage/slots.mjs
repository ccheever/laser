import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const [wasm, trace, ...tests] = process.argv.slice(2)
const { instance } = await WebAssembly.instantiate(readFileSync(wasm))
const { memory, __heap_base, laser_la_slot_trace } = instance.exports
const p = __heap_base.value
memory.grow(10)
for (const name of tests) {
  new Uint32Array(memory.buffer, p, 1)[0] = 0
  assert.equal(instance.exports['laser_' + name](p), 0, name)
  assert.equal(new Uint32Array(memory.buffer, p, 1)[0], 1, name)
}
const bytes = readFileSync(trace)
const rows = new Uint32Array(bytes.buffer, bytes.byteOffset, bytes.byteLength / 4)
const src = [], expected = []
for (let i = 0; i < rows.length; i += 10) {
  if (rows[i] >= 100) continue
  src.push(...rows.slice(i, i + 6))
  expected.push(...rows.slice(i + 6, i + 10))
}
// An arena test can grow Wasm memory, invalidating earlier JS views.
const args = new Uint32Array(memory.buffer, p, 10)
let top = p + 40
for (const [i, n, size] of [[0, src.length, 4], [2, expected.length, 4], [4, 721, 8], [6, 40960, 8]]) {
  args[i] = top
  args[i + 1] = n
  top += n * size
}
new Uint8Array(memory.buffer, p + 40, top - p - 40).fill(0)
new Uint32Array(memory.buffer, args[0], args[1]).set(src)
const out = args[2]
new Uint32Array(memory.buffer, out, expected.length).fill(0xdeadbeef)
assert.equal(laser_la_slot_trace(p, p + 8, p + 16, p + 24, p + 32), 0)
assert.equal(new Uint32Array(memory.buffer, p + 32, 1)[0], expected.length / 4)
assert.deepEqual([...new Uint32Array(memory.buffer, out, expected.length)], expected)
console.log(expected.length / 4)
