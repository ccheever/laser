const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const result = () => new DataView(api.memory.buffer)
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_'))
for (const name of tests) {
    result().setUint8(ptr, 0)
    assert.equal(api[name](ptr), 0, name)
    // A growing K arena can replace the memory buffer during the call.
    assert.equal(result().getUint8(ptr), 1, name)
}
assert(tests.length > 0)
console.log(tests.length)
