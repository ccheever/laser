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
for (const [first, count, index] of [[0, 3, 0], [1, 2, 1], [1, 3, 0], [0, 1, 1], [0, 0, 0], [4, 1, 0]]) {
  const ok = first + count <= 3 && index < count
  new DataView(wasm.memory.buffer).setUint32(offset, 42, true)
  assert.equal(wasm.laser_cp_site_contract(first, count, index, offset), ok ? 0 : 4)
  assert.equal(new DataView(wasm.memory.buffer).getUint32(offset, true), ok ? 30 + first + index : 42)
}
