const fs = require('node:fs')
const w = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('tests.wasm'))).exports
const p = w.memory.grow(1)*65536
const flag = new Uint8Array(w.memory.buffer)
const tests = Object.keys(w).filter(x=>x.startsWith("laser_test_"))
for (const name of tests) {
  flag[p]=0
  if (w[name](p) || !flag[p]) throw Error(name)
}
console.log(tests.length)
