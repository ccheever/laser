const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const result = api.memory.grow(1) * 65536
const bytes = new DataView(api.memory.buffer)
const tests = Object.keys(api).filter(key => key.startsWith("laser_test_ash_"))
if (!tests.length) throw Error("no wasm tests")
for (const name of tests) {
    bytes.setUint8(result, 0)
    if (api[name](result) !== 0 || bytes.getUint8(result) !== 1) throw Error(name)
}
console.log(tests.length)
