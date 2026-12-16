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
// Invalid output pages must fail the public precondition (LaserError 4).
// The adjacent valid sizes are exercised in the portable K tests.
if (k.laser_ses_history_window) {
    const base = k.memory.grow(1) * 65536
    const view = new DataView(k.memory.buffer, base, 512)
    view.setUint32(96, base + 256, true)
    view.setUint32(104, base + 320, true)
    view.setUint32(108, 1, true)
    const window = k.laser_ses_history_window(base, base+96, 1, base+104, base+128)
    if (window !== 4) throw Error("single output row status "+window)
    view.setUint32(108, 0, true)
    const release = k.laser_ses_history_release(base+104, 1n, 2n, 3n, base+128)
    if (release !== 4) throw Error("empty release page status "+release)
}
console.log(n)
