const fs = require('node:fs')
const assert = require('node:assert/strict')
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = wasm.memory.grow(1) * 65536
const data = new DataView(wasm.memory.buffer)
const names = process.argv.slice(3)
assert(names.length > 0)
for (const name of names) {
  data.setUint32(ptr, 0, true)
  assert.equal(wasm["laser_" + name](ptr), 0, name)
  assert.equal(data.getUint8(ptr), 1, name)
}
console.log(names.length, "wasm replays passed")
