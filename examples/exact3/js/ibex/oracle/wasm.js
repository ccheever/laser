const bytes = require("node:fs").readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const tests = Object.keys(w).filter(name => name.startsWith("laser_test_ibx_"))
if (!tests.length) throw Error("missing Wasm tests")
const stack = w.__stack_pointer.value
if (stack < 1048576) throw Error("missing linked Wasm stack")
const p = w.memory.grow(1) * 65536
for (const name of tests) {
  const result = new Uint8Array(w.memory.buffer)
  result[p] = 0
  if (w[name](p) || result[p] !== 1 || stack !== w.__stack_pointer.value) throw Error(name)
}
console.log("Wasm tests", tests.length)
