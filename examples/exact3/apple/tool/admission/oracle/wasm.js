const fs = require('node:fs')
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(n => n.startsWith('laser_test_'))
if (tests.length !== Number(process.argv[3])) throw Error('unexpected wasm test count ' + tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  let status
  try { status = api[name](slot) }
  catch (err) { throw Error(name + ' trapped: ' + err.message) }
  if (status !== 0 || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name)
}
console.log(tests.length, 'Wasm replays')

