const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const index of [-1, 0, 1, 2, 3, 4]) {
  const values = [1, 1, 1, 1, 7]
  if (index >= 0) values[index] = index === 4 ? 8 : 0
  const view = new DataView(wasm.memory.buffer)
  view.setUint32(offset, 0xeeeeeeee, true)
  assert.equal(wasm.laser_cp_mounted_contract(...values, offset), index < 0 ? 0 : 4)
  assert.equal(view.getUint32(offset, true), index < 0 ? 1 : 0xeeeeeeee)
}
