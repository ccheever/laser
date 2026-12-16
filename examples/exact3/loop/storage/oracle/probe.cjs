const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const port = new WebAssembly.Instance(mod).exports
const p = port.memory.grow(1) * 65536
const status = port.laser_lo_storage_probe(p)
if (status !== 0) throw Error('K trap ' + status)
console.log(new DataView(port.memory.buffer).getUint32(p,true))
