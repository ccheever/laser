import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync('history.wasm'))
const base = k.__heap_base.value
k.memory.grow(1)
let calls = 0

// Each module has its own memory. Marshal the three slice descriptors,
// input bytes, published prefix and length across the Wasm import.
function forward(dst, code, text, delivery, ret) {
  const src = new DataView(rust.memory.buffer)
  const target = new DataView(k.memory.buffer)
  const word = p => src.getUint32(p, true)
  const cap = word(dst + 4)
  const bytes = new Uint8Array(k.memory.buffer)
  let cursor = base + 28
  for (const [offset, slice] of [[8, code], [16, text]]) {
    const size = word(slice + 4)
    assert(cursor + size + cap <= base + 65536)
    target.setUint32(base + offset, cursor, true)
    target.setUint32(base + offset + 4, size, true)
    bytes.set(new Uint8Array(rust.memory.buffer, word(slice), size), cursor)
    cursor += size
  }
  target.setUint32(base, cursor, true)
  target.setUint32(base + 4, cap, true)
  const status = k.laser_gc_history_fragment(base, base + 8, base + 16, delivery, base + 24)
  assert.equal(status, 0)
  const n = target.getUint32(base + 24, true)
  assert(n <= cap)
  new Uint8Array(rust.memory.buffer, word(dst), cap).set(bytes.subarray(cursor, cursor + n))
  src.setUint32(ret, n, true)
  calls++
  return status
}
const { instance: { exports: rust } } = await WebAssembly.instantiate(
  readFileSync('content.wasm'), {env: { laser_gc_history_fragment: forward }})
assert.equal(rust.identical(), 1)
assert(calls > 0)
console.log('Content wasm32 probe passed', calls)
