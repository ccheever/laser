const fs = require('node:fs')
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(wasm).exports
const names = Object.keys(api).filter(n => n.startsWith('laser_test_cp_data_'))
if (names.length !== Number(process.argv[3]) || !names.length) throw Error(names)
const ptr = api.memory.grow(1) * 65536
const bytes = new Uint8Array(api.memory.buffer)
for (const name of names) {
    bytes[ptr] = 0
    const status = api[name](ptr)
    if (status !== 0 || bytes[ptr] !== 1) throw Error(name + ' ' + status)
}
console.log(names.length + ' wasm tests passed')
