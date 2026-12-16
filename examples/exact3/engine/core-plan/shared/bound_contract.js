const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const kind of [0, 1, 2, 3, 0xffffffff]) {
  const view = new DataView(wasm.memory.buffer)
  view.setUint32(offset, 0xeeeeeeee, true)
  assert.equal(wasm.laser_cp_style_contract(kind, offset), kind <= 2 ? 0 : 4)
  assert.equal(view.getUint32(offset, true), kind <= 2 ? kind : 0xeeeeeeee)
}
