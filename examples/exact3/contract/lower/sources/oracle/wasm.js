const fs = require('node:fs')
const assert = require('node:assert/strict')
const suite = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('wasm.wasm'))).exports
const names = Object.keys(suite).filter(k => k.startsWith('laser_test_cl_'))
assert.equal(names.length, Number(process.argv[2]))
const bytes = new Uint8Array(suite.memory.buffer)
const result = bytes.length - 8
for (const name of names) {
  bytes[result] = 0
  assert.equal(suite[name](result), 0, name)
  assert.equal(bytes[result], 1, name)
}
console.log(names.length, 'wasm tests passed')
