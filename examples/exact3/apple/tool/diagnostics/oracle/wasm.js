const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_at_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
const slot = Number(api.__heap_base.value)
api.memory.grow(1)
const memory = new Uint8Array(api.memory.buffer)
for (const name of tests) {
  memory[slot] = 0
  if (api[name](slot) !== 0 || memory[slot] !== 1) throw Error(name)
}
console.log(tests.length, 'Wasm replays')
