const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const w = new WebAssembly.Instance(mod).exports
const ptr = w.memory.grow(1) * 65536
const cases = Object.keys(w).filter(name => name.startsWith('laser_gd_check_'))
if (cases.length !== Number(process.argv[3])) throw Error('export count ' + cases.length)
for (const name of cases) {
  new DataView(w.memory.buffer).setUint8(ptr, 0)
  const status = w[name](ptr)
  if (status || new DataView(w.memory.buffer).getUint8(ptr) !== 1)
    throw Error(name + ' failed, status ' + status)
}
console.log(cases.length)
