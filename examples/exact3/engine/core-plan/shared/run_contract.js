const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const invoke = wasm.laser_cp_run_contract
for (const [site, action, marked, reply, status, expected] of [
  [4, 1, 0, 2, 0, 5], [1, 0, 0, 1, 0, 9], [0, 1, 1, 0, 0, 10],
  [5, 1, 0, 2, 4], [4, 0, 1, 1, 4], [1, 1, 0, 3, 4]
]) {
  const offset = 1024
  const memory = new DataView(wasm.memory.buffer)
  memory.setUint32(offset, 0xeeeeeeee, true)
  assert.equal(invoke(site, action, marked, reply, offset), status)
  assert.equal(memory.getUint32(offset, true), status ? 0xeeeeeeee : expected)
}
