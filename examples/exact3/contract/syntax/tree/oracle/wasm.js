const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("joined.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const heap = api.memory.grow(1) * 65536
const data = new Uint8Array(api.memory.buffer)
const words = new Uint32Array(api.memory.buffer)
for (const [s, n] of [[":hover x", 6], ["::hover x", 0xffffffff], [":disabled ", 9], ["", 0xffffffff]]) {
  data.set(Buffer.from(s), heap + 16)
  words[heap / 4] = heap + 16
  words[heap / 4 + 1] = s.length
  assert.equal(api.laser_cs_state_of(heap, heap + 8), 0)
  assert.equal(words[heap / 4 + 2], n)
}
console.log("4 wasm state queries passed")
