const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const tests = Object.keys(api).filter(n => n.startsWith(process.argv[4] || "laser_test_base_"))
if (tests.length !== Number(process.argv[3])) throw Error("missing wasm tests")
const ptr = api.memory.grow(1)*65536
for (const n of tests) {
  const result = new Uint8Array(api.memory.buffer)
  result[ptr]=0
  if (api[n](ptr) || result[ptr] !== 1) throw Error(n)
}
