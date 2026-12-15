const bytes = require("node:fs").readFileSync(process.argv[2])
const compiled = new WebAssembly.Module(bytes)
const names = WebAssembly.Module.exports(compiled).map(e => e.name).filter(n => n.startsWith("laser_test_"))
for (const name of names) {
  const w = new WebAssembly.Instance(compiled).exports
  const p = w.memory.grow(1) * 65536
  const status = w[name](p)
  if (status || new Uint8Array(w.memory.buffer)[p] !== 1) throw Error(name)
}
console.log(names.length)
