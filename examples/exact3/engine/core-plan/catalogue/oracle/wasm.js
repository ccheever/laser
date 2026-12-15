const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const wasm = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const names = Object.keys(wasm).filter(s => /^(laser_)?test_cp_catalogue_/.test(s))
if (names.length !== Number(process.argv[3])) throw Error("missing exports " + names.length)
const ptr = Number(wasm.__heap_base)
wasm.memory.grow(1)
let failures = 0
for (const name of names) {
  const view = new DataView(wasm.memory.buffer)
  view.setUint32(ptr, 0xffffffff, true)
  const status = wasm[name](ptr)
  const row = view.getUint32(ptr,true)
  if (status || row) {
    failures++
    console.error(name, status, row)
  }
}
console.log(names.length - failures + "/" + names.length + " passed in wasm32")
if (failures) process.exitCode = 1
