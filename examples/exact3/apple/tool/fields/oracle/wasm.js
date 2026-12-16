const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('fields.wasm'))).exports
const tests = Object.keys(api).filter(name => name.startsWith('laser_test_at_fields_'))
if (!tests.length || tests.length !== Number(process.argv[2])) throw Error(tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const status = api[name](slot)
  if (status || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name + ' status ' + status)
}
console.log(tests.length)
