const fs = require("fs")
const moduleBytes = fs.readFileSync("test.wasm")
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const out = api.memory.grow(1) * 65536
let count = 0
for (const [name, test] of Object.entries(api)) {
    if (!name.startsWith("laser_test_")) continue
    new Uint8Array(api.memory.buffer)[out] = 0
    if (test(out) !== 0 || new Uint8Array(api.memory.buffer)[out] !== 1) throw Error(name)
    count++
}
console.log(count)
