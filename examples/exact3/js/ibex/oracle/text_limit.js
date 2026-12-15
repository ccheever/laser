// Wasm32 passes a slice by address as {u32 data, u32 count}.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const count = 1 << 25
const slice = w.memory.grow(1 + count / 65536) * 65536
const data = slice + 16
const mem = new Uint8Array(w.memory.buffer)
const dv = new DataView(w.memory.buffer)
dv.setUint32(slice, data, true)
function measure(len) {
  dv.setUint32(slice + 4, len, true)
  dv.setUint32(slice + 8, 99, true)
  assert.equal(w.laser_ibx_measure(slice, 0, slice + 8), 0)
  return dv.getUint32(slice + 8, true)
}
mem.fill(128, data, data + count + 1)
assert.equal(measure(1), 7)
assert.equal(measure(count), 67108869)
mem[data + count] = 65
assert.equal(measure(count + 1), 0)
console.log("Latin-1 expansion limit and first refusal passed")
