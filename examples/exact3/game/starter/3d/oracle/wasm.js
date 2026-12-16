const fs = require('fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('suite.wasm'))).exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
let n = 0
for (const name of Object.keys(api).filter(k=>k.startsWith('laser_test_'))) {
    const status = api[name](ptr)
    const result = new Uint8Array(api.memory.buffer)[ptr]
    if (status || result !== 1) throw Error(name+' status '+status+' result '+result)
    n++
}
console.log(n)
