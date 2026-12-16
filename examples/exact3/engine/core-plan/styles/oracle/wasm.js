const fs = require('node:fs')
const {exports: w} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("suite.wasm")))
const ptr = w.memory.grow(1)*65536
const names = Object.keys(w).filter(x=>x.startsWith("laser_test_cp_styles_"))
for (const n of names) {
  if (w[n](ptr)!==0 || new Uint8Array(w.memory.buffer)[ptr]!==1) throw Error(n)
}
console.log(names.length)
