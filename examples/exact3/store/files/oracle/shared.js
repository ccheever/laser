const bytes = require("node:fs").readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const address = api.memory.grow(1) * 65536
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_"))
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[address] = 0
  if (api[name](address) || new Uint8Array(api.memory.buffer)[address] !== 1) throw Error(name)
}
console.log(tests.length)
