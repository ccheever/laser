const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
// Arena growth can replace the buffer on any call. Reacquire the view after it.
const ret = () => new DataView(api.memory.buffer)
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_'))
if (process.argv.length > 3) assert.deepEqual(tests.slice().sort(), process.argv.slice(3).sort())
for (const name of tests) {
    ret().setUint8(ptr, 0)
    assert.equal(api[name](ptr), 0, name)
    assert.equal(ret().getUint8(ptr), 1, name)
}
assert(tests.length > 0)
console.log(tests.length)
