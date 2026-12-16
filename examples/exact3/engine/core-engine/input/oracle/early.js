const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const failed = []
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_ce_'))
assert(tests.length)
for (const name of tests) {
    new DataView(api.memory.buffer).setUint8(ptr, 0)
    if (api[name](ptr) !== 0 || !new DataView(api.memory.buffer).getUint8(ptr)) failed.push(name)
}
console.log(JSON.stringify(failed))
