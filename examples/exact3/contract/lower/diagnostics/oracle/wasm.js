const assert = require("node:assert/strict")
const bytes = require("node:fs").readFileSync("wasm.wasm")
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const names = Object.keys(w).filter(x=>x.startsWith("laser_test_cl_diagnostics_"))
assert.equal(names.length, Number(process.argv[2]))
for (const name of names) {
  const pos = w.memory.buffer.byteLength - 8
  new Uint8Array(w.memory.buffer)[pos]=0
  assert.equal(w[name](pos),0,name)
  assert.equal(new Uint8Array(w.memory.buffer)[pos],1,name)
}
console.log(names.length,"Wasm tests passed")
