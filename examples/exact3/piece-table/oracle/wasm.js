const fs = require("node:fs")
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const e = new WebAssembly.Instance(m).exports
const addr = e.memory.grow(1) * 65536
let count = 0
for (const [name, f] of Object.entries(e)) {
    if (!name.startsWith("laser_test_")) continue
    const mem = new Uint8Array(e.memory.buffer)
    mem[addr] = 0
    if (f(addr) || mem[addr] !== 1) throw new Error(name)
    count++
}
if (!count) throw new Error("No tests")
console.log(count, "Wasm tests passed")
