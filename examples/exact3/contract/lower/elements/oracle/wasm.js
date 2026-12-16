const assert = require('node:assert/strict')
const bytes = require('node:fs').readFileSync('suite.wasm')
const k = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = k.memory.grow(1) * 65536
for (const name of process.argv.slice(2)) {
  new Uint8Array(k.memory.buffer)[ptr] = 0
  assert.equal(k['laser_' + name](ptr), 0, name)
  assert.equal(new Uint8Array(k.memory.buffer)[ptr], 1, name)
}
console.log(process.argv.length - 2)
