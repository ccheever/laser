const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const [op, count, result] of [[0, 0], [1, 0], [3, 0], [3, 1, 12], [2, 7], [0, 1, 12], [1, 1, 12], [2, 8, 8]]) {
  const view = new DataView(wasm.memory.buffer)
  view.setUint32(offset, 0xeeeeeeee, true)
  assert.equal(wasm.laser_cp_timer_contract(op, count, offset), result === undefined ? 4 : 0)
  assert.equal(view.getUint32(offset, true), result ?? 0xeeeeeeee)
}
