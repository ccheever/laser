const fs = require("node:fs")
const assert = require("node:assert/strict")
const [modulePath, ...tests] = process.argv.slice(2)
const wasm = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(modulePath))).exports
const result = wasm.memory.grow(1) * 65536
const value = new Uint8Array(wasm.memory.buffer)
assert.ok(tests.length)
for (const test of tests) {
  value[result] = 0
  assert.equal(wasm["laser_"+test](result), 0, test)
  assert.equal(value[result], 1, test)
}
console.log(tests.length+" wasm replays passed")
