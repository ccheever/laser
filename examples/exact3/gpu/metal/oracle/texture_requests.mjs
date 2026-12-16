// Verify a finished joined wasm32 artifact without a Metal device.
// Layout follows the generated GmTextureCopy and GdRect bindings.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const p = (api.__heap_base.value + 7) & ~7
if (api.memory.buffer.byteLength < p + 320) api.memory.grow(1)
const view = new DataView(api.memory.buffer)
const u32 = (offset, n) => view.setUint32(p + offset, Number(n), true)
const u64 = (offset, n) => view.setBigUint64(p + offset, n, true)
const inputs = new Uint8Array(api.memory.buffer, p, 160)
const result = new Uint8Array(api.memory.buffer, p + 160, 112)
const vectors = readFileSync(new URL('../shared/copy.tsv', import.meta.url), 'utf8')
let traces = 0
let refusals = 0
for (const line of vectors.trim().split('\n')) {
  const [read, offset, pitch, layer, level, x, y, w, h, action, ...words] = line.split('\t').map(BigInt)
  const index = traces % 5
  inputs.fill(0x17)
  for (const [i, word] of [1n, offset, pitch, 2n].entries()) u64(i * 8, word)
  u32(32, index)
  u32(36, layer)
  u32(40, level)
  // Two wasm32 slice descriptors, then five rectangles. Only one is the requested rectangle.
  u32(48, p + 64)
  u32(52, 5)
  u32(56, p + 160)
  u32(60, 13)
  for (const [i, word] of [x, y, w, h].entries()) u32(64 + index * 16 + i * 4, word)

  function request(wanted) {
    result.fill(0x87)
    const before = inputs.slice()
    u32(272, 42)
    assert.equal(api.laser_gm_texture_request(p, p + 48, Number(read), p + 56, p + 272), 0)
    assert.deepEqual(inputs, before)
    assert.equal(view.getUint32(p + 272, true), Number(wanted))
    if (wanted) {
      assert.equal(words.length, 13)
      for (const [i, v] of words.entries()) assert.equal(view.getBigUint64(p + 160 + 8 * i, true), v)
      assert.ok(result.slice(104).every(b => b === 0x87))
      traces++
    } else {
      assert.ok(result.every(b => b === 0x87))
      refusals++
    }
  }
  request(action)
  for (let n = 0; n < 13; n++) {
    u32(60, n)
    request(0)
  }
  u32(60, 13)
  u32(32, 5)
  request(0)
  u32(32, index)
  u64(0, 0n)
  request(0)
  u64(0, 1n)
  u64(24, 0n)
  request(0)
}
assert.ok(traces > 0 && refusals === 16 * traces)
console.log(JSON.stringify({ traces, refusals }))
