const fs = require('node:fs')
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const addr = api.memory.grow(1) * 65536
let count = 0
for (const [name, fn] of Object.entries(api)) {
    if (!name.startsWith('laser_test_')) continue
    new Uint8Array(api.memory.buffer)[addr] = 0
    if (fn(addr) !== 0 || new Uint8Array(api.memory.buffer)[addr] !== 1) throw Error(name)
    count++
}
if (!count) throw Error('no tests exported')
console.log(count, 'wasm tests passed')
