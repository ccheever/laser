const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("a.wasm")
const e = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const out = e.memory.grow(1) * 65536
const tests = Object.keys(e).filter(name => name.startsWith("laser_test_"))
assert.equal(tests.length, Number(process.argv[2]))
for (const name of tests) {
  new Uint8Array(e.memory.buffer)[out] = 0
  assert.equal(e[name](out), 0, name)
  assert.equal(new Uint8Array(e.memory.buffer)[out], 1, name)
}
