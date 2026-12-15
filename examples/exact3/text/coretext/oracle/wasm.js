// Exercise the same vector tests through the wasm32 result-pointer ABI.
const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const {exports: api} = new WebAssembly.Instance(mod)
const ptr = api.memory.grow(1) * 65536
const names = Object.keys(api).filter(n => n.startsWith("laser_test_"))
if (!names.length) throw Error("no exported tests")
for (const name of names) {
  const result = new Uint8Array(api.memory.buffer, ptr, 1)
  result[0] = 0
  if (api[name](ptr) !== 0 || result[0] !== 1) throw Error(name)
}
console.log(names.length)
