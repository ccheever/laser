const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(w).filter(name => name.startsWith("laser_test_base_"))
if (!tests.length) throw Error("missing Wasm tests")
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  const result = new Uint8Array(w.memory.buffer)
  result[p] = 0
  if (w[name](p) || result[p] !== 1) throw Error(name)
  if (process.argv[3] === "--heap" && !w.base_heap_ok()) throw Error("unreleased Arena in " + name)
}
if (process.argv[3] === "--heap" && !w.base_heap_grew()) throw Error("Arena never grew")
console.log("Wasm tests", tests.length)
