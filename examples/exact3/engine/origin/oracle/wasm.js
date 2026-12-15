const fs = require("node:fs")
const moduleBytes = fs.readFileSync(process.argv[2])
const wasm = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const ptr = wasm.memory.grow(1) * 65536
const heap = new Uint8Array(wasm.memory.buffer)
let count = 0
for (const [name, test] of Object.entries(wasm)) {
  if (!name.startsWith("laser_test_")) continue
  heap[ptr] = 0
  const status = test(ptr)
  if (status !== 0 || heap[ptr] !== 1) {
    throw Error(name + " status " + status + " result " + heap[ptr])
  }
  count++
}
if (!count) throw Error("No exported tests")
console.log(count)
