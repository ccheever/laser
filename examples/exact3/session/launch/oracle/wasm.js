const fs = require("node:fs")
const moduleK = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
if (WebAssembly.Module.imports(moduleK).length) throw Error("unresolved imports")
const k = new WebAssembly.Instance(moduleK).exports
const ptr = k.memory.grow(1) * 65536
const output = new Uint8Array(k.memory.buffer, ptr, 8)
const details = process.argv[3] === "--results"
const failed = []
const names = Object.keys(k).filter(x => x.startsWith("laser_test_ses_"))
for (const name of names) {
    output.fill(0)
    const status = k[name](ptr)
    if (status !== 0 || output[0] !== 1) {
        if (!details) throw Error(name+" status "+status+" value "+output[0])
        failed.push({name:name.slice(6), status})
    }
}
console.log(details ? JSON.stringify({tests:names.length,failed}) : names.length)
if (failed.length) process.exitCode = 1
