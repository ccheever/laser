const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(w).filter(name => name.startsWith("laser_test_sw_"))
if (!tests.length) throw Error("missing Wasm tests")
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  const view = new Uint8Array(w.memory.buffer)
  view[p] = 0
  if (w[name](p) || view[p] !== 1) throw Error(name)
}
console.log(tests.length)
