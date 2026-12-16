const fs = require("node:fs")
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const k = new WebAssembly.Instance(mod).exports
const p = k.memory.grow(1) * 65536
const status = k.laser_lo_checks_probe(p)
if (status) throw Error("K trap " + status)
const result = new DataView(k.memory.buffer).getUint32(p, true)
if (result) throw Error("Failed test " + result)
