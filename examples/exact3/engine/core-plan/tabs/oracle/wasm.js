const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm"))).exports
const ptr = api.memory.buffer.byteLength
api.memory.grow(1)
const tests = Object.keys(api).filter(k => k.includes("test_cp_tabs_"))
if (!tests.length) throw Error("no tests exported")
for (const name of tests) {
  const status = api[name](ptr)
  const result = new DataView(api.memory.buffer).getUint32(ptr, true)
  if (status || result) throw Error([name, status, result])
}
console.log(tests.length)
