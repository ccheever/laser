const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const tag of [0, 1, 2, 3, 4, 5, 0xffffffff]) {
  new DataView(wasm.memory.buffer).setUint32(offset, 42, true)
  assert.equal(wasm.laser_cp_write_contract(tag, offset), tag <= 4 ? 0 : 4)
  assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), tag <= 4 ? tag : 42)
}
