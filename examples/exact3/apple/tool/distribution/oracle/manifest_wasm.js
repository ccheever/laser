const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const tests = Object.keys(api).filter(k => k.startsWith("laser_test_"))
if (tests.length !== Number(process.argv[3]) || !tests.length) throw Error("missing Wasm cases")
const ptr = Number(api.__heap_base.value)
api.memory.grow(1)
for(const test of tests) {
  new Uint8Array(api.memory.buffer)[ptr] = 0
  if(api[test](ptr) !== 0 || new Uint8Array(api.memory.buffer)[ptr] !== 1) throw Error(test)
}
console.log(tests.length)
