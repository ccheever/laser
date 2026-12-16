const code = require('fs').readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(code)).exports
const names = Object.keys(api).filter(s => s.startsWith('laser_test_at_products_'))
if (names.length !== Number(process.argv[3])) throw Error('wasm count ' + names.length)
const result = api.memory.grow(1) * 65536
for (const name of names) {
  new Uint8Array(api.memory.buffer)[result] = 0
  const status = api[name](result)
  if (status || new Uint8Array(api.memory.buffer)[result] !== 1) throw Error(name + ' failed ' + status)
}
console.log(names.length, 'Wasm checks passed')
