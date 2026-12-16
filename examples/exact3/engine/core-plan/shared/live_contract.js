const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (let op = 0; op < 4; op++) {
  for (let size = 0; size <= 5; size++) {
    const allowed = op < 2 ? size === 4 : size >= (op === 2 ? 3 : 1)
    new DataView(wasm.memory.buffer).setUint32(offset, 0xeeeeeeee, true)
    assert.equal(wasm.laser_cp_live_contract(op, size, offset), allowed ? 0 : 4)
    const actual = new DataView(wasm.memory.buffer).getUint32(offset, true)
    assert.equal(actual, allowed ? Number(op === 0) : 0xeeeeeeee)
  }
}
