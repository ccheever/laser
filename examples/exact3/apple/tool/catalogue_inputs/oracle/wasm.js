const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('portable.wasm'))).exports
const keys = Object.keys(api).filter(k => k.startsWith('laser_test_'))
if (!keys.length || keys.length !== Number(process.argv[2])) throw Error(keys.length+' cases')
const slot = api.memory.grow(1) * 65536
for (const k of keys) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  if (api[k](slot) !== 0 || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(k)
}
console.log(keys.length)
