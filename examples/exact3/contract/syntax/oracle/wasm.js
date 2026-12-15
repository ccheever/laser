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
