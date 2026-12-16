const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(w).filter(name => name.startsWith("laser_test_"))
const flags = Object.keys(w).filter(name => name.startsWith("hit_"))
if (flags.length !== Number(process.argv[3]) || tests.length !== Number(process.argv[4])) {
  throw Error("missing coverage flags or tests")
}
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  const result = new Uint8Array(w.memory.buffer)
  result[p] = 0
  if (w[name](p) || new Uint8Array(w.memory.buffer)[p] !== 1) throw Error(name)
}
const missing = flags.filter(name => w[name].value !== 1)
if (missing.length) throw Error("unvisited functions " + missing.join(", "))
console.log(tests.length, "tests entered", flags.length, "implementation functions")
