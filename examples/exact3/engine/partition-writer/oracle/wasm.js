const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const instance = new WebAssembly.Instance(new WebAssembly.Module(bytes))
const w = instance.exports
w.memory.grow(1)
const ptr = w.__heap_base.value
let passed = 0
for (const [name, run] of Object.entries(w)) {
  if (!name.startsWith("laser_test_pw_")) continue
  const result = new Uint8Array(w.memory.buffer, ptr, 1)
  result[0] = 0
  if (run(ptr) || result[0] !== 1) throw Error(name)
  passed++
}
if (!passed) throw Error("missing exports")
console.log(passed)
