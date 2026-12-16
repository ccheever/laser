const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
let n = 0
for (const name in api) {
  if (!name.includes("test_cp_windows")) continue
  const status = api[name](ptr)
  const result = new DataView(api.memory.buffer).getUint32(ptr, true)
  if (status || result) throw Error([name, status, result])
  n++
}
if (!n) throw Error("missing wasm tests")
console.log(n)
