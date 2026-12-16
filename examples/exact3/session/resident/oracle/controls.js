// Each bad arm must disagree with its own successful control.
const fs = require("node:fs")
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const ptr = k.memory.grow(1) * 65536
function accepted(name) {
    new Uint8Array(k.memory.buffer, ptr, 8).fill(0)
    const status = k["laser_ses_audit_" + name](ptr)
    return status === 0 && new Uint8Array(k.memory.buffer, ptr, 8)[0] === 1
}
let n = 0
for (let i = 1; i <= Number(process.argv[3]); ++i) {
    if (!accepted("clean_"+i) || accepted("fault_"+i)) throw Error("seed " + i)
    ++n
}
console.log(n)
