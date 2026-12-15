const fs = require('node:fs')
const assert = require('node:assert/strict')
const m = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const off = m.memory.grow(1) * 65536
let passed = 0
const bytes = new Uint8Array(m.memory.buffer)
const view = new DataView(bytes.buffer)
assert.equal(m.laser_test_jv_array_index(off), 0)
assert.equal(bytes[off], 1)
++passed
for (const [s, ok] of [['4294967295', true], ['4294967296', false], ['01', false]]) {
  bytes.set(Buffer.from(s), off + 32)
  view.setUint32(off + 16, off + 32, true)
  view.setUint32(off + 20, s.length, true)
  assert.equal(m.laser_jv_array_index(off + 16, off), 0)
  assert.equal(view.getUint8(off + 8), Number(ok))
  if (ok) assert.equal(view.getBigUint64(off, true), BigInt(s))
  ++passed
}
console.log(passed, 'Wasm32 index checks')
