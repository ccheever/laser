const fs = require('node:fs')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = api.__heap_base.value
api.memory.grow(1)
const data = new Uint8Array(api.memory.buffer)
const cases = Object.keys(api).filter(k => k.startsWith('laser_test_'))
if (cases.length !== Number(process.argv[3]) || !cases.length) throw Error('missing tests')
for (const key of cases) {
    data[p] = 0
    const status = api[key](p)
    if (status || data[p] !== 1) throw Error(key+' status '+status)
}
console.log(cases.length)
