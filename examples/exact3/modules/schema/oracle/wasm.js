const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(w).filter(name => name.startsWith("laser_test_"))
if (!tests.length) throw Error("missing Wasm tests")
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(w.memory.buffer)[p] = 0
  const status = w[name](p)
  // A K arena can grow memory and detach the view used to clear the slot.
  const value = new Uint8Array(w.memory.buffer)[p]
  if (status !== 0 || value !== 1) throw Error(name + " status=" + status + " value=" + value)
}
console.log("Wasm tests", tests.length)
