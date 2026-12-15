const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = api.memory.grow(1) * 65536
const bytes = new Uint8Array(api.memory.buffer)
let count = 0
for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith('laser_test_ea_')) continue
    bytes[ptr] = 0
    const status = test(ptr)
    if (status || bytes[ptr] !== 1) throw Error(name + ' status ' + status)
    count++
}
if (!count) throw Error('missing Wasm tests')
console.log(count, 'Wasm tests passed')
