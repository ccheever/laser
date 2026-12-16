const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_at_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const status = api[name](slot)
  // An internal arena may have detached the previous JS view.
  const value = new Uint8Array(api.memory.buffer)[slot]
  if (status !== 0 || value !== 1) throw Error(name + ' status=' + status + ' value=' + value)
}
console.log(tests.length, 'Wasm replays')
