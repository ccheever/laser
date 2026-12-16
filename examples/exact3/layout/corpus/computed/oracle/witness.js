const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const names = Object.keys(api).filter(name => name.startsWith("laser_test_lc_"))
if (!names.length) throw Error("missing test exports")
const dst = api.memory.grow(1) * 65536
for (const name of names) {
  new DataView(api.memory.buffer).setUint8(dst, 0)
  let status
  try {
    status = api[name](dst)
  } catch (error) {
    if (!(error instanceof WebAssembly.RuntimeError)) throw error
    status = 1
  }
  if (status || new DataView(api.memory.buffer).getUint8(dst) !== 1) {
    console.error(name)
    process.exit(1)
  }
}
console.log(names.length)
