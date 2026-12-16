const fs = require("node:fs")
const {exports: api} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("faults.wasm")))
const slot = api.memory.grow(1) * 65536
const refused = {}
for (const fn of process.argv.slice(2)) {
  for (const name of Object.keys(api).filter(n => n.startsWith("laser_test_at_lists_" + fn + "_"))) {
    const bytes = new Uint8Array(api.memory.buffer)
    bytes[slot] = 0
    const status = api[name](slot)
    if (status !== 0) throw Error(name + " trapped instead of returning a different answer")
    if (new Uint8Array(api.memory.buffer)[slot] === 0) {
      refused[fn] = name
      break
    }
  }
}
console.log(JSON.stringify(refused))
