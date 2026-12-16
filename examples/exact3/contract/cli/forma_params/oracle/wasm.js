const fs = require('fs')
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('cases.wasm'))).exports
let count = 0
for (const key of Object.keys(e).filter(k => k.startsWith('laser_test_cli_'))) {
    const addr = e.memory.buffer.byteLength
    e.memory.grow(1)
    if (e[key](addr) !== 0 || !new Uint8Array(e.memory.buffer)[addr]) throw Error(key)
    count++
}
console.log(count)
