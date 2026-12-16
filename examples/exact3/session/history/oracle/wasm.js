const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const moduleK = new WebAssembly.Module(bytes)
if (WebAssembly.Module.imports(moduleK).length) throw Error("unresolved imports")
const k = new WebAssembly.Instance(moduleK).exports
const ptr = k.memory.grow(1) * 65536
const output = new Uint8Array(k.memory.buffer, ptr, 8)
let n = 0
for (const name of Object.keys(k).filter(x => x.startsWith("laser_test_ses_"))) {
    output.fill(0)
    const status = k[name](ptr)
    if (status !== 0 || output[0] !== 1) throw Error(name+" status "+status+" value "+output[0])
    ++n
}
if (k.laser_ses_history_joined_archive) {
    const loan = k.memory.grow(3) * 65536
    const result = new Uint8Array(k.memory.buffer, ptr, 8)
    result.fill(0)
    const descriptor = new DataView(k.memory.buffer, loan, 8)
    descriptor.setUint32(0, loan + 8, true)
    descriptor.setUint32(4, 16970, true)
    const status = k.laser_ses_history_joined_archive(loan, ptr)
    if (status !== 0 || result[0] !== 1) throw Error("archive loan status "+status+" value "+result[0])
    ++n
}
console.log(n)
