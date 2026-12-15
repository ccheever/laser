const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("a.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const p = e.memory.grow(1) * 65536
const expected = new Map([[2, 11n], [6, 100n], [10, 13n], [14, 14n]])
for (const key of [...Array(20).keys(), 0xffffffff]) {
  new DataView(e.memory.buffer).setBigUint64(p, 1234n, true)
  assert.equal(e.laser_lookup(key, p), 0)
  assert.equal(new DataView(e.memory.buffer).getBigUint64(p, true), expected.get(key) ?? 0n)
}
