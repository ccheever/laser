const fs = require('fs')
const mod = new WebAssembly.Module(fs.readFileSync('tests.wasm'))
const { memory, laser_cli_fe_wasm } = new WebAssembly.Instance(mod, {}).exports
const offset = memory.grow(1) * 65536
const status = laser_cli_fe_wasm(offset)
const result = new DataView(memory.buffer).getUint32(offset, true)
if (status || result) throw new Error(`wasm status ${status}, first failed vector ${result}`)
console.log('wasm replay passed')
