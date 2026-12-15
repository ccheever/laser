const fs = require("node:fs")
const exportsK = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const tests = Object.keys(exportsK).filter(name => name.startsWith("laser_test_cc_"))
if (!tests.length) throw Error("missing exports")
const p = Number(exportsK.__heap_base.value)
exportsK.memory.grow(1)
const bytes = new Uint8Array(exportsK.memory.buffer)
for (const test of tests) {
  bytes[p] = 0
  if (exportsK[test](p) !== 0 || bytes[p] !== 1) throw Error(test)
}
console.log(tests.length, "wasm replays")
