const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_'))
for (const name of tests) {
    new DataView(api.memory.buffer).setUint8(ptr, 0)
    assert.equal(api[name](ptr), 0, name)
    // A journal stack allocation can grow memory and detach the old buffer.
    assert.equal(new DataView(api.memory.buffer).getUint8(ptr), 1, name)
}
assert(tests.length > 0)
console.log(tests.length)
