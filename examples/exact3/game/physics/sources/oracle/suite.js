const fs = require('fs')
const {exports: k} = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync('suite.wasm')))
const dst = k.memory.grow(1) * 65536
const status = k.laser_ps_all(dst)
if (status) throw Error('wasm suite trapped with status ' + status)
console.log(new DataView(k.memory.buffer).getUint32(dst, true))
