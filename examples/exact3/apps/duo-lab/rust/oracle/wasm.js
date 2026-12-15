const fs = require('fs')
const moduleBytes = fs.readFileSync("app.wasm")
const wasm = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const slot = wasm.memory.grow(1) * 65536
const result = new Uint8Array(wasm.memory.buffer)
let count = 0
for (const [name, fn] of Object.entries(wasm)) {
  if (!name.startsWith('laser_test_')) continue
  result[slot] = 0
  if (fn(slot) !== 0 || result[slot] !== 1) throw Error(name)
  count++
}
console.log(count)
