import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync('history.wasm'))
const base = k.__heap_base.value
k.memory.grow(1)
let calls = 0

// Each module has its own memory. Marshal the two slice descriptors,
// input bytes, published prefix and length across the Wasm import.
function forward(name, dst, tag, a, b, text, ...args) {
  const ret = args.pop()
  const src = new DataView(rust.memory.buffer)
  const target = new DataView(k.memory.buffer)
  const word = p => src.getUint32(p, true)
  const size = word(text + 4)
  const cap = word(dst + 4)
  assert(size + cap + 20 <= 65536)
  const data = base + 20
  const buffer = data + size
  const bytes = new Uint8Array(k.memory.buffer)
  bytes.set(new Uint8Array(rust.memory.buffer, word(text), size), data)
  for (const [i, v] of [buffer, cap, data, size].entries()) target.setUint32(base + i * 4, v, true)
  const status = k[name](base, tag, a, b, base + 8, ...args, base + 16)
  assert.equal(status, 0)
  const n = target.getUint32(base + 16, true)
  assert(n <= cap)
  new Uint8Array(rust.memory.buffer, word(dst), cap).set(bytes.subarray(buffer, buffer + n))
  src.setUint32(ret, n, true)
  calls++
  return status
}
const { instance: { exports: rust } } = await WebAssembly.instantiate(
  readFileSync('content.wasm'),  {env: {
    laser_gc_history_display: forward.bind(null, 'laser_gc_history_display'),
    laser_gc_history_display_piece: forward.bind(null, 'laser_gc_history_display_piece')
  }})
assert.equal(rust.identical(), 1)
assert(calls > 0)
console.log('Content wasm32 probe passed', calls)
