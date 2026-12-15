// All test functions return a bool through the generated C ABI.
const fs = require("node:fs")
const assert = require("node:assert/strict")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const wasm = new WebAssembly.Instance(mod, {}).exports
const addr = wasm.memory.grow(1) * 65536
const output = new Uint8Array(wasm.memory.buffer, addr, 1)
let count = 0
for (const [name, test] of Object.entries(wasm)) {
    if (!name.startsWith("laser_test_wg_")) continue
    output[0] = 0
    assert.equal(test(addr), 0, name)
    assert.equal(output[0], 1, name)
    count++
}
assert.equal(count, Number(process.argv[3]))
console.log(count, "wasm replay tests passed")
