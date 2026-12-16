const fs = require('fs')
const moduleBytes = fs.readFileSync(process.argv[2])
const instance = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes), {})
const api = instance.exports
let count = 0
const result = Number(api.__heap_base.value)
api.memory.grow(1)
for (const [name, run] of Object.entries(api)) {
  if (!name.includes('test_ce_drawing_')) continue
  const bytes = new Uint8Array(api.memory.buffer)
  bytes[result] = 0
  if (run(result) !== 0 || new Uint8Array(api.memory.buffer)[result] !== 1) throw Error(name)
  count++
}
if (!count) throw Error("missing Wasm test exports")
console.log(count)
