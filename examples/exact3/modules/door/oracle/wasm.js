const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const names = Object.keys(w).filter(n => n.startsWith("laser_test_"))
const p = w.memory.grow(1) * 65536
for (const name of names) {
  const dst = new Uint8Array(w.memory.buffer)
  dst[p] = 0
  if (w[name](p) || dst[p] !== 1) throw Error(name)
}
console.log(names.length)
