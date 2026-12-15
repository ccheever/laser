const bytes = require("node:fs").readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_"))
if (tests.length !== Number(process.argv[3])) throw Error("Wasm count " + tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const code = api[name](slot)
  if (code || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name + " status " + code)
}
console.log(tests.length)
