const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_at_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
const slot = api.memory.buffer.byteLength
api.memory.grow(1)
let memory = new Uint8Array(api.memory.buffer)
for (const name of tests) {
  memory[slot] = 0
  const status = api[name](slot)
  memory = new Uint8Array(api.memory.buffer)
  if (status !== 0 || memory[slot] !== 1) throw Error(name + " status=" + status + " value=" + memory[slot])
}
console.log(tests.length, 'Wasm replays')
