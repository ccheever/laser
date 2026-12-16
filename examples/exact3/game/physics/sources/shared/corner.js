const fs = require('fs')
const assert = require('node:assert/strict')
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('corner.wasm'))).exports
const dst = k.memory.grow(1) * 65536
assert.equal(k.laser_ps_corner_guard(2,dst),0)
assert.equal(new DataView(k.memory.buffer).getUint32(dst,true),4)
assert.equal(k.laser_ps_corner_guard(3,dst),4)
