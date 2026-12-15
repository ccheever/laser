const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(require('node:fs').readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const memory = new DataView(api.memory.buffer)
memory.setUint32(ptr, 0xffffffff, true)
assert.equal(api.laser_lo_test_records(ptr), 0)
assert.equal(memory.getUint32(ptr, true), 0)
