const fs = require("node:fs")
const lib = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("cases.wasm"))).exports
const slot = lib.memory.grow(1) * 65536
const tests = Object.keys(lib).filter(key => key.startsWith("laser_test_link_"))
if (!tests.length || tests.length !== Number(process.argv[2])) throw Error("Missing tests")
for (const test of tests) {
  new Uint8Array(lib.memory.buffer)[slot] = 0
  const status = lib[test](slot)
  if (status !== 0 || new Uint8Array(lib.memory.buffer)[slot] !== 1) throw Error(test)
}
console.log(tests.length)
