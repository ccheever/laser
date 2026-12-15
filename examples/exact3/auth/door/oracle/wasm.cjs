const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const p = api.memory.grow(1) * 65536
const result = new Uint8Array(api.memory.buffer, p, 1)
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_"))
for (const test of tests) {
  result[0] = 0
  const status = api[test](p)
  if (status || result[0] !== 1) throw Error(test + " returned " + status)
}
console.log(tests.length)
