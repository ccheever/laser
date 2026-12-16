// Exercise the joined wasm32 ABI with full and partial 64-key windows.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_gm_library_key, laser_gm_variant_find } = instance.exports
const p = (__heap_base.value + 7) & ~7
if (memory.buffer.byteLength < p + 128 + 4096) memory.grow(1)
const view = new DataView(memory.buffer, p)
const data = new Uint8Array(memory.buffer, p, 128 + 4096)
function slice(at, offset, length) {
  view.setUint32(at, p + offset, true)
  view.setUint32(at + 4, length, true)
  return p + at
}
function result(fn, args, expected) {
  view.setUint32(24, ~expected, true)
  assert.equal(fn(...args, p + 24), 0)
  assert.equal(view.getUint32(24, true), expected)
}
const shader = data.subarray(32, 64)
const layout = data.subarray(64, 96)
const keys = data.subarray(128)
const s = slice(0, 32, 32)
const l = slice(8, 64, 32)
let queries = 0
let refusals = 0
for (let i = 0; i < 64; i++) {
  shader.fill(0x80 + (i >> 4))
  layout.fill(0xff)
  layout[31] = i
  const row = keys.subarray(i * 64, (i + 1) * 64)
  for (let size = 0; size < 64; size++) {
    row.fill(0xa5)
    result(laser_gm_library_key, [s, l, slice(16, 128 + 64 * i, size)], 0)
    assert.ok(row.every(x => x === 0xa5))
    refusals++
  }
  result(laser_gm_library_key, [s, l, slice(16, 128 + 64 * i, 64)], 64)
  assert.deepEqual(row, data.subarray(32, 96))
}
const before = keys.slice()
for (let n = 0; n <= 64; n++) {
  const window = slice(16, 128, n * 64)
  for (let i = 0; i <= 64; i++) {
    shader.fill(0x80 + (i >> 4))
    layout[31] = i
    result(laser_gm_variant_find, [window, s, slice(8, 64, 0)], Math.min(n, i & ~15))
    result(laser_gm_variant_find, [window, s, slice(8, 64, 32)], Math.min(n, i))
    queries += 2
  }
}
for (let size = 1; size < 64; size++) {
  result(laser_gm_variant_find, [slice(16, 128, size), s, l], 0xffffffff)
  refusals++
  if (size === 32) continue
  result(laser_gm_variant_find, [slice(16, 128, 4096), s, slice(8, 64, size)], 0xffffffff)
  refusals++
}
assert.deepEqual(keys, before)
console.log(JSON.stringify({ keys: 64, queries, refusals }))
