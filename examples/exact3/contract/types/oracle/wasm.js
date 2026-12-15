const fs = require('node:fs')
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2])))
const p = k.memory.grow(1) * 65536
const result = new Uint8Array(k.memory.buffer)
const names = Object.keys(k).filter(n => n.startsWith("laser_test_ct_"))
if (!names.length) throw Error("no test exports")
for (const name of names) {
  result[p] = 0
  if (k[name](p) || result[p] !== 1) throw Error(name)
}
console.log(names.length)
