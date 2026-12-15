// Additional test of the single-owner heap used only for the Wasm vector replay.
// Exercise the real slow path at exactly 64 KiB and then one element beyond.
const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync(process.argv[2])
const module006 = new WebAssembly.Module(bytes)
assert.deepEqual(WebAssembly.Module.imports(module006), [])
const w = new WebAssembly.Instance(module006).exports
const page = 65536
const p = w.memory.grow(5) * page
const memory = new Uint8Array(w.memory.buffer)
const view = new DataView(memory.buffer)
const src = p + page
const dst = src + 2 * page
function slice(at, buffer, length) {
  view.setUint32(at, buffer, true)
  view.setUint32(at + 4, length, true)
}
for (const [entry, stride, words] of [[w.laser_base_bytes, 1, 1], [w.laser_base_records, 16, 2]]) {
  const capacity = page / stride
  const size = capacity + 1
  for (let i = 0; i < size * stride; ++i) memory[src+i] = (i * 13 + 7) & 255
  for (const overflow of [false, true]) {
    memory.fill(42, dst, dst + size * stride)
    const ops = overflow ? [1n << 32n, BigInt(capacity) << 32n, (1n << 32n) + 1n] : [BigInt(capacity) << 32n]
    ops.forEach((op, i) => view.setBigUint64(p + 64 + i * 8, op, true))
    slice(p, src, size * words)
    slice(p + 8, p + 64, ops.length)
    slice(p + 16, dst, size * words)
    slice(p + 24, p + 96, ops.length)
    assert.equal(entry(p, p + 8, p + 16, p + 24, p + 32), 0)
    const n = overflow ? 2 : capacity
    assert.equal(view.getBigInt64(p + 32, true), BigInt(n))
    const trace = overflow ? [1n, (4n << 32n) | 1n, 2n] : [BigInt(n)]
    trace.forEach((t, i) => assert.equal(view.getBigUint64(p + 96 + i * 8, true), t))
    assert.deepEqual(memory.slice(dst, dst + n * stride), memory.slice(src, src + n * stride))
    assert(memory.subarray(dst + n * stride, dst + size * stride).every(b => b === 42))
    assert.equal(w.base_heap_ok(), 1)
    assert.equal(w.base_heap_grew(), 1)
  }
}
console.log("Wasm heap boundary and rollback passed for bytes and records")
