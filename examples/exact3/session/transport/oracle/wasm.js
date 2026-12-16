const fs = require("node:fs")
const bytes = fs.readFileSync(process.argv[2])
const moduleK = new WebAssembly.Module(bytes)
if (WebAssembly.Module.imports(moduleK).length) throw Error("unresolved imports")
const k = new WebAssembly.Instance(moduleK).exports
const ptr = k.memory.grow(1) * 65536
// Arena growth can detach a borrowed ArrayBuffer during the call.
const result = () => new Uint8Array(k.memory.buffer, ptr, 8)
let n = 0
for (const name of Object.keys(k).filter(x => x.startsWith("laser_test_ses_"))) {
    result().fill(0)
    const status = k[name](ptr)
    const output = result()
    if (status !== 0 || output[0] !== 1) throw Error(name+" status "+status+" value "+output[0])
    ++n
}
console.log(n)
