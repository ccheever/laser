const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_at_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
// Reserve the result byte beyond the original memory. A decoder
// arena can grow memory and detach the view during an exported call.
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const status = api[name](slot)
  if (status !== 0 || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name)
}
console.log(tests.length, 'Wasm replays')
