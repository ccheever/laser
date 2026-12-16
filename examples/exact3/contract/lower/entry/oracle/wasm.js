const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("suite.wasm")
const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const mem = new Uint8Array(wasm.memory.buffer)
const at = mem.length - 8
for (const name of process.argv.slice(2)) {
  mem[at] = 0
  assert.equal(wasm["laser_" + name](at), 0, name)
  assert.equal(mem[at], 1, name)
}
for (const name of ["defs","frames"]) {
  const fn=wasm["laser_cl_component_tier_compiles_"+name]
  assert.equal(fn(2,at),0)
  assert.notEqual(fn(3,at),0)
}
