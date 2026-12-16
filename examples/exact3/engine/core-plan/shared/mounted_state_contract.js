const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const op of [0, 1]) {
  for (let flags = 0; flags < 6; flags++) {
    new DataView(wasm.memory.buffer).setUint32(offset, 42, true)
    assert.equal(wasm.laser_cp_state_contract(op, flags, offset), flags === 3 ? 0 : 4)
    assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), flags === 3 ? (op ? 15 : 12) : 42)
  }
}
