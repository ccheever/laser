const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const tests = Object.keys(k).filter(name => name.startsWith("laser_test_lx_"))
if (!tests.length) throw Error("missing replay exports")
for (const test of tests) {
  const memory = new Uint8Array(k.memory.buffer)
  memory[32] = 0
  if (k[test](32) !== 0 || memory[32] !== 1) throw Error(test)
}
console.log(tests.length)
