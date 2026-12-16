const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const [op, n, expected] of [
  [0, 0, 0], [0, 5, 1], [0, 6], [1, 4, 1], [1, 5, 0], [1, 6],
  [2, 1], [3, 0], [3, 1, 17], [3, 2],
]) {
  new DataView(wasm.memory.buffer).setUint32(offset, 42, true)
  assert.equal(wasm.laser_cp_intent_contract(op, n, offset), expected === undefined ? 4 : 0)
  assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), expected ?? 42)
}
