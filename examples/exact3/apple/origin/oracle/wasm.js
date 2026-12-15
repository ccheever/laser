const fs = require("node:fs")
const moduleBytes = fs.readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const tests = Object.keys(api).filter(k => k.startsWith("laser_test_ao_"))
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const status = api[name](slot)
  if (status || new Uint8Array(api.memory.buffer)[slot] !== 1) throw new Error(name)
}
console.log(tests.length)
