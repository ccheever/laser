const fs = require("node:fs")
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("tests.wasm")))
const tests = Object.keys(api).filter(name => name.startsWith("laser_test_at_typography_"))
if (tests.length !== Number(process.argv[2])) throw Error("incomplete Wasm suite")
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  const answer = new Uint8Array(api.memory.buffer)
  answer[slot] = 0
  const status = api[name](slot)
  if (status || answer[slot] !== 1) throw Error(name + " status " + status)
}
console.log(tests.length)
