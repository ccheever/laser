const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const prefix = process.argv[3] === "all" ? "laser_test_" : "laser_test_cd_"
const tests = Object.keys(w).filter(name => name.startsWith(prefix))
if (!tests.length) throw Error("no exported tests")
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  const result = new Uint8Array(w.memory.buffer)
  result[p] = 0
  if (w[name](p) || new Uint8Array(w.memory.buffer)[p] !== 1) throw Error(name)
}
console.log(tests.length)
