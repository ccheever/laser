const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const invoke = wasm.laser_cp_settings_contract
for (const [phase, size, next, status] of [
  [1, 1, 1, 0], [2, 0, 0, 0], [3, 1, 1, 4], [0, 2, 1, 4], [0, 1, 2, 4]
]) {
  const offset = 1024
  new DataView(wasm.memory.buffer).setUint32(offset, 0xeeeeeeee, true)
  assert.equal(invoke(phase, size, next, offset), status)
  assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), status ? 0xeeeeeeee : 0)
}
