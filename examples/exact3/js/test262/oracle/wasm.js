const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const instance = new WebAssembly.Instance(mod)
const { memory } = instance.exports
const result = memory.grow(1) * 65536
const view = new DataView(memory.buffer)
let passed = 0
for (const [name,fn] of Object.entries(instance.exports)) {
    if (!name.startsWith("laser_test_")) continue
    view.setUint8(result, 0)
    const status = fn(result)
    if (status !== 0 || view.getUint8(result) !== 1) {
        throw Error(name + " status " + status)
    }
    passed++
}
if (!passed) throw Error("missing wasm tests")
console.log(passed)
