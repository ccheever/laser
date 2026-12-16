const fs = require("node:fs")
const moduleBytes = fs.readFileSync("tests.wasm")
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes))
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_at_lists_"))
if (tests.length !== Number(process.argv[2]) || !tests.length) throw Error("Unexpected test count " + tests.length)
const cell = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[cell] = 0
  const status = api[name](cell)
  if (status || new Uint8Array(api.memory.buffer)[cell] !== 1) throw Error(name + " returned status " + status)
}
console.log(tests.length, "Wasm checks")
