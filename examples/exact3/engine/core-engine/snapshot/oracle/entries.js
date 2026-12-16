const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const names = JSON.parse(process.argv[3])
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const tests = WebAssembly.Module.exports(mod).map(x => x.name).filter(n => n.startsWith('laser_probe_'))
assert(tests.length > 0)
function failure(id) {
    const api = new WebAssembly.Instance(mod).exports
    const ptr = api.memory.grow(1) * 65536
    for (const test of tests) {
        new DataView(api.memory.buffer).setUint8(ptr, 0)
        const status = api[test](id, ptr)
        if (status !== 0 || new DataView(api.memory.buffer).getUint8(ptr) !== 1) return test
    }
    return null
}
assert.equal(failure(0), null)
const refused = {}
for (let i = 0; i < names.length; ++i) {
    const test = failure(i + 1)
    if (test) refused[names[i]] = test.replace('laser_probe_', 'test_')
}
console.log(JSON.stringify({entries: names.length, cases: tests.length, refused}))
