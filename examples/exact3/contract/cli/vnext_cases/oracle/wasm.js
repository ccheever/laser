const fs = require('node:fs')
const assert = require('node:assert/strict')
const bytes = fs.readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const result = w.memory.grow(1) * 65536
const names = process.argv.slice(3)
for (const name of names) {
  new Uint8Array(w.memory.buffer)[result] = 0xff
  assert.equal(w['laser_' + name](result), 0, name + ' trapped')
  assert.equal(new Uint8Array(w.memory.buffer)[result], 1, name)
}
console.log(names.length)
