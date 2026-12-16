const fs = require('fs')
const assert = require('assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('canvas.wasm'))).exports
const result = api.memory.grow(1) * 65536
const names = Object.keys(api).filter(name => name.startsWith('laser_test_at_canvas_'))
assert(names.length > 0)
for (const name of names) {
    new Uint8Array(api.memory.buffer)[result] = 0
    assert.equal(api[name](result), 0, name)
    assert.equal(new Uint8Array(api.memory.buffer)[result], 1, name)
}
console.log(names.length)
