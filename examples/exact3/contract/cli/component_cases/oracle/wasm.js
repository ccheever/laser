const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("component.wasm")
const mod = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const result = mod.memory.grow(2) * 65536
const code = mod.laser_cli_component_suite(result)
assert.equal(code, 0)
const view = new DataView(mod.memory.buffer)
assert.equal(view.getUint32(result, true), 0)
