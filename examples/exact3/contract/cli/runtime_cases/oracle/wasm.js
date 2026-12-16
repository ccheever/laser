const fs = require('node:fs')
const assert = require('node:assert/strict')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = w.memory.grow(1)*65536
const names = Object.keys(w).filter(name => name.startsWith("laser_test_cli_runtime_cases_"))
for (const name of names) {
  new DataView(w.memory.buffer).setUint8(base,2)
  assert.equal(w[name](base),0,name)
  assert.equal(new DataView(w.memory.buffer).getUint8(base),1,name)
}
console.log(names.length)
