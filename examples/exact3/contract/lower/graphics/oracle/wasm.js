const fs = require("node:fs")
const assert = require("node:assert/strict")
const lib = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("test.wasm"))).exports
const tests = Object.keys(lib).filter(k => k.startsWith("laser_test_cl_graphics_"))
assert.equal(tests.length, Number(process.argv[2]))
const ptr = lib.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(lib.memory.buffer)[ptr] = 0
  assert.equal(lib[name](ptr), 0, name)
  assert.equal(new Uint8Array(lib.memory.buffer)[ptr], 1, name)
}
console.log(tests.length, "wasm tests passed")
