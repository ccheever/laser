const fs = require('node:fs')
const moduleBytes = fs.readFileSync(process.argv[2])
const w = new WebAssembly.Instance(new WebAssembly.Module(moduleBytes)).exports
const p = w.memory.grow(1) * 65536
if (w.laser_gd_grid_imports(p) !== 0) throw Error('Record round trip refused')
console.log(new DataView(w.memory.buffer).getUint32(p, true))
