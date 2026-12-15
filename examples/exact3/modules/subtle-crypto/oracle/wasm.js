let total = 0
for (const path of process.argv.slice(2)) {
  const bytes = require("node:fs").readFileSync(path)
  const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
  const tests = Object.keys(w).filter(name => name.startsWith("laser_test_"))
  if (!tests.length) throw Error("missing Wasm tests")
  const p = w.memory.grow(1) * 65536
  for (const name of tests) {
    const result = new Uint8Array(w.memory.buffer)
    result[p] = 0
    if (w[name](p) || result[p] !== 1) throw Error(name)
  }
  total += tests.length
}
console.log("Wasm tests", total)
