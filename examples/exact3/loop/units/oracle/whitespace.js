const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const expected = fs.readFileSync(process.argv[3])
assert.equal(expected.length,0x110000)
const ptr = api.memory.grow(1)*65536
const b = Buffer.from(api.memory.buffer)
let tested = 0
for (let i=0; i<expected.length; i++) {
  if (i>=0xd800 && i<0xe000) continue
  b[ptr]=2
  assert.equal(api.laser_base_whitespace(i,ptr),0)
  assert.equal(b[ptr],expected[i],String(i))
  tested++
}
console.log(tested)
