const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const api = new WebAssembly.Instance(mod).exports
const ptr = api.memory.grow(1) * 65536
const ret = new DataView(api.memory.buffer)
const words = []
for (let channel = 0; channel < 256; channel++) {
    assert.equal(api.laser_ce_srgb(channel, ptr), 0)
    words.push(ret.getUint32(ptr, true))
}
console.log(JSON.stringify(words))
