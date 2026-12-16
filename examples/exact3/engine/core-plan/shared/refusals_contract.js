const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod).exports
const offset = 1024
for (const tag of [0,1,2,3,4,5,6,7,256,0xffffffff]) {
  for (const second of [0,1,0xffffffff]) {
    const ok = tag <= 6 && (tag === 1 || tag === 5 || second === 0)
    new DataView(wasm.memory.buffer).setUint32(offset, 42, true)
    assert.equal(wasm.laser_cp_refusal_contract(tag, second, offset), ok ? 0 : 4)
    assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), ok ? tag : 42)
  }
}
