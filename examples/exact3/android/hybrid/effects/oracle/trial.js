const assert = require("node:assert/strict")
const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync("trial.wasm"))
assert.deepEqual(WebAssembly.Module.imports(mod), [])
const k = new WebAssembly.Instance(mod).exports
const ptr = k.memory.grow(1) * 65536
const flag = new Uint8Array(k.memory.buffer)
const names = []
for (const [name, run] of Object.entries(k)) {
    if (!name.startsWith("laser_test_ah_")) continue
    flag[ptr] = 0
    assert.equal(run(ptr), 0, name)
    assert.equal(flag[ptr], 1, name)
    names.push(name.slice("laser_".length))
}
assert(names.length > 0)
fs.writeFileSync("wasm.json", JSON.stringify(names))
