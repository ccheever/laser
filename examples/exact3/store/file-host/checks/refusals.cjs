const fs = require("node:fs")
const assert = require("node:assert/strict")
const wasm = new WebAssembly.Module(fs.readFileSync("portable.wasm"))
const names = JSON.parse(fs.readFileSync("refusals.json", "utf8"))
for (const name of names) {
    const api = new WebAssembly.Instance(wasm).exports
    const ptr = api.memory.grow(1) * 65536
    assert.equal(api["laser_" + name](0, ptr), 4, name)
}
console.log(JSON.stringify({contracts: names.length}))
