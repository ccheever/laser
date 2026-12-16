const fs = require("node:fs")
const assert = require("node:assert/strict")
const mod = new WebAssembly.Module(fs.readFileSync("tests.wasm"))
const api = new WebAssembly.Instance(mod).exports
const result = api.__heap_base.value
api.memory.grow(1)
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_cli_"))
assert(tests.length > 0)
for (const name of tests) {
    new Uint8Array(api.memory.buffer)[result] = 0
    assert.equal(api[name](result), 0, name)
    assert.equal(new Uint8Array(api.memory.buffer)[result], 1, name)
}
console.log(tests.length)
