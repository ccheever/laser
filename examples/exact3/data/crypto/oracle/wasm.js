const fs = require("node:fs")
const {exports: e} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const tests = Object.keys(e).filter(name => name.startsWith("laser_test_" + process.argv[3]))
if (!tests.length) throw Error("missing tests")
const p = Number(e.__heap_base.value)
e.memory.grow(1)
for (const name of tests) {
    const result = new Uint8Array(e.memory.buffer, p, 1)
    result[0] = 0
    const status = e[name](p)
    if (status || result[0] !== 1) throw Error(name + " failed " + status)
}
console.log(tests.length, "Wasm tests passed")
