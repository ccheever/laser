const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleK = new WebAssembly.Module(fs.readFileSync('suite.wasm'))
assert.equal(WebAssembly.Module.imports(moduleK).length, 0)
const e = new WebAssembly.Instance(moduleK).exports
const p = e.__heap_base.value
e.memory.grow(1)
const status = e.laser_jic_suite(p)
assert.equal(status, 0)
const failed = new DataView(e.memory.buffer).getUint32(p, true)
assert.equal(failed, 0, 'failed replay number ' + failed)
