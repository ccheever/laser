const fs = require("node:fs")
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(m).exports
const p = api.memory.grow(1) * 65536
const result = new Uint8Array(api.memory.buffer)
let count = 0
for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith("laser_test_cl_")) continue
    result[p] = 0
    if (test(p) !== 0 || result[p] !== 1) throw Error(name)
    count++
}
if (!count) throw Error("empty suite")
console.log(count)
