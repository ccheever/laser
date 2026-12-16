const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const result = api.memory.grow(1) * 65536
const bytes = new DataView(api.memory.buffer)
const tests = Object.keys(api).filter(key => key.startsWith("laser_test_ash_"))
if (!tests.length) throw Error("no wasm tests")
if (process.argv[3]) {
    const source = fs.readFileSync(process.argv[3], "utf8")
    const expected = [...source.matchAll(/^(?:pub )?fn (test_ash_\w+)\(/gm)].map(m => "laser_"+m[1])
    require("node:assert/strict").deepEqual(tests.slice().sort(), expected.sort())
}
for (const name of tests) {
    bytes.setUint8(result, 0)
    if (api[name](result) !== 0 || bytes.getUint8(result) !== 1) {
        console.error("Failed vector", name)
        process.exit(1)
    }
}
console.log(tests.length)
