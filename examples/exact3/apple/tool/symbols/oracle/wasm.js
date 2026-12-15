const fs = require("node:fs")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[3] || "suite.wasm"))).exports
const names = Object.keys(api).filter(n => n.startsWith("laser_test_"))
if (names.length !== Number(process.argv[2])) throw Error("Wasm count " + names.length)
const slot = Number(api.__heap_base.value)
api.memory.grow(1)
for (const name of names) {
  new Uint8Array(api.memory.buffer)[slot] = 0
  if (api[name](slot) !== 0 || new Uint8Array(api.memory.buffer)[slot] !== 1) throw Error(name)
}
console.log(names.length, "Wasm replays")
