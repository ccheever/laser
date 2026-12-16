const fs = require("node:fs")
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[3] || "tests.wasm")))
const tests = Object.keys(api).filter(key => key.startsWith("laser_test_at_navigation_"))
if (tests.length !== Number(process.argv[2])) throw Error("wrong test count " + tests.length)
const slot = api.memory.grow(1) * 65536
for (const name of tests) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  const status = api[name](slot)
  if (status || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name + " status " + status)
}
console.log(tests.length, "Wasm replays")
