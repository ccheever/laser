const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("constants.wasm")
const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
for (const name of process.argv.slice(2)) {
  const pos = wasm.memory.buffer.byteLength - 8
  new Uint8Array(wasm.memory.buffer)[pos] = 0
  assert.equal(wasm["laser_" + name](pos), 0, name)
  assert.equal(new Uint8Array(wasm.memory.buffer)[pos], 1, name)
}
