const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const w = new WebAssembly.Instance(mod).exports
const ptr = w.memory.grow(1) * 65536
const tests = Object.keys(w).filter(name => name.startsWith('laser_test_gd_'))
assert.ok(tests.length)
for (const name of tests) {
    new Uint8Array(w.memory.buffer)[ptr] = 0
    assert.equal(w[name](ptr), 0, name)
    assert.equal(new Uint8Array(w.memory.buffer)[ptr], 1, name)
}
console.log(tests.length)
