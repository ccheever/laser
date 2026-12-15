const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("syntax.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const heap = api.memory.grow(1) * 65536
const data = new Uint8Array(api.memory.buffer)
const words = new Uint32Array(api.memory.buffer)
for (const [unit, expected] of [["px", 0], ["ch", 11], ["x", 0xffffffff], ["", 0xffffffff]]) {
  data.set(Buffer.from(unit), heap + 16)
  words[heap / 4] = heap + 16
  words[heap / 4 + 1] = unit.length
  assert.equal(api.laser_cs_known_unit_static(heap, heap + 8), 0)
  assert.equal(words[heap / 4 + 2], expected)
}
console.log("4 wasm unit queries passed")

const corpus = require("node:fs").readFileSync("cases.bin")
let cursor = 0
let cases = 0
let count = 0
function next() {
  const x = corpus.readUInt32LE(cursor)
  cursor += 4
  return x
}
while (cursor < corpus.length) {
  const n = next()
  const line = next(), col = next(), sid = next()
  const rows = next(), t = next(), e = next(), b = next()
  const src = corpus.subarray(cursor, cursor + n)
  cursor += n
  const buf = heap + 128
  const raw = buf + Math.ceil(n / 4) * 4
  const stack = raw + rows * 20
  const need = stack + (n + 1) * 4 - api.memory.buffer.byteLength
  if (need > 0) api.memory.grow(Math.ceil(need / 65536))
  const mem = Buffer.from(api.memory.buffer)
  mem.set(src, buf)
  new Uint32Array(api.memory.buffer, heap, 6).set([buf, n, raw, rows * 5, stack, n+1])
  assert.equal(api.laser_cs_scan_raw(heap, heap+8, heap+16, heap+32), 0)
  assert.equal(mem.readUInt32LE(heap + 32), 0)
  assert.equal(mem.readUInt32LE(heap + 40), rows)
  assert(mem.subarray(raw, stack).equals(corpus.subarray(cursor, cursor + rows*20)))
  cursor += rows*20 + t*40 + e*28 + b
  count += rows
  cases++
}
console.log(cases, "Wasm scans matched", count, "raw tokens")
