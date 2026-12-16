const fs = require('node:fs')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const fresh = () => new WebAssembly.Instance(mod).exports
const probe = fresh()
const p = probe.memory.grow(1)*65536
const status = probe.laser_lo_storage_probe(p)
let failure = status ? 'trap '+status : new DataView(probe.memory.buffer).getUint32(p,true)
if (!failure && probe.laser_lo_storage_bad_loan) {
    const test = fresh()
    const code = test.laser_lo_storage_bad_loan(test.memory.grow(1)*65536)
    if (code !== 4) failure = 'missing precondition refusal'
}
console.log(failure)
