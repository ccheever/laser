const fs = require('node:fs')
const moduleBytes = fs.readFileSync(process.argv[2])
const e = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const tests = Object.keys(e).filter(k => k.startsWith("laser_test_ec_"))
if (!tests.length) throw Error("no tests exported")
const p = Number(e.__heap_base.value)
e.memory.grow(1)
const data = new Uint8Array(e.memory.buffer)
for (const name of tests) {
  data[p] = 0
  if (e[name](p) !== 0 || data[p] !== 1) throw Error(name)
}
console.log(tests.length, "wasm replays")
