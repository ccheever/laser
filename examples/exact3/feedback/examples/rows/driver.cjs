const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("a.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const p = e.memory.grow(1) * 65536
// Two slice descriptors, the source and destination spans and the result.
const words = new Uint32Array(e.memory.buffer, p, 9)
words.set([p + 16, 1, p + 24, 1, 2, 7, 0, 0, 0])
for (const len of [1, 0]) {
  words[1] = len
  assert.equal(e.laser_transfer(p, p + 8, p + 32), 0)
  assert.deepEqual([...words.slice(6)], [2, 7, len])
}
