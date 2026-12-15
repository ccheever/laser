// The freestanding ABI returns a status and writes a boolean through
// the last argument. Give it a fresh page beyond the module's data.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const names = JSON.parse(fs.readFileSync("tests.json", "utf8"))
const moduleBytes = fs.readFileSync("portable.wasm")
const instance = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes))
const api = instance.exports
const tests = Object.keys(api).filter(n => n.startsWith("laser_test_fh_"))
assert.deepEqual(tests.sort(), names.map(n => "laser_" + n).sort())
const ptr = api.memory.grow(1) * 65536
let passed = 0
for (const name of names) {
    const bytes = new Uint8Array(api.memory.buffer)
    bytes[ptr] = 0
    const status = api["laser_" + name](ptr)
    assert.equal(status, 0, name)
    assert.equal(bytes[ptr], 1, name)
    passed++
}
console.log(JSON.stringify({passed, node: process.version}))
