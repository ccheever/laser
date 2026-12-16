const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const ptr = w.memory.grow(1) * 65536
for (const name of Object.keys(w).filter(name => name.startsWith("laser_test_sw_"))) {
  const view = new Uint8Array(w.memory.buffer)
  view[ptr] = 0
  try {
    if (!w[name](ptr) && view[ptr] === 1) continue
  } catch (e) {
    if (!(e instanceof WebAssembly.RuntimeError)) throw e
  }
  console.log(name)
  process.exitCode = 1
  break
}
