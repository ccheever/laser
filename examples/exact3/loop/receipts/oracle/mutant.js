const fs = require('node:fs')
const assert = require('node:assert/strict')
const m = new WebAssembly.Module(fs.readFileSync('trial.wasm'))
const api = new WebAssembly.Instance(m).exports
const p = api.memory.grow(1)*65536
let n = 0
for(const [name, test] of Object.entries(api)) {
    if (!name.startsWith("laser_test_lo_receipts_")) continue
    const bytes = new Uint8Array(api.memory.buffer)
    bytes[p]=0
    assert.equal(test(p),0,name)
    assert.equal(bytes[p],1,name)
    n++
}
assert.equal(n,Number(process.argv[2]))
