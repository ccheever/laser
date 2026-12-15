const fs = require('node:fs')
const moduleBytes = fs.readFileSync(process.argv[2])
const instance = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes))
const api = instance.exports
const addr = api.memory.grow(1) * 65536
const cases = Object.keys(api).filter(n => n.startsWith("laser_test_"))
if (cases.length === 0) throw Error("missing K cases")
for (const key of cases) {
    new DataView(api.memory.buffer).setUint8(addr, 0)
    if (api[key](addr) || new DataView(api.memory.buffer).getUint8(addr) !== 1)
        throw Error(key)
}
console.log(cases.length)
