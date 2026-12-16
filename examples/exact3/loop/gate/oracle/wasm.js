const fs = require('node:fs')
const assert = require('node:assert/strict')
const moduleK = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.equal(WebAssembly.Module.imports(moduleK).length, 0)
const k = new WebAssembly.Instance(moduleK).exports
const pos = k.memory.grow(1)*65536
const bytes = Buffer.from(k.memory.buffer)
const tests = Object.keys(k).filter(name => name.startsWith('laser_test_lo_gate_'))
assert(tests.length > 0)
for (const name of tests) {
  bytes[pos] = 0
  assert.equal(k[name](pos), 0, name)
  assert.equal(bytes[pos], 1, name)
}
console.log(tests.length)
