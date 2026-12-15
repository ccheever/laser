const fs = require("node:fs")
const m = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const e = new WebAssembly.Instance(m).exports
// A Wasm C-ABI slice argument is the address of two little-endian u32s.
const base = e.memory.grow(8) * 65536
const mem = new Uint8Array(e.memory.buffer)
const view = new DataView(mem.buffer)
const result = base + 24
const nodes = base + 32
const pool = nodes + 32768 * 8
const output = pool + 65536
function slice(at, ptr, length) {
    view.setUint32(at, ptr, true)
    view.setUint32(at + 4, length, true)
    return at
}
let count = 0
for (const [name, f] of Object.entries(e)) {
    const hosted = name.startsWith("laser_host_")
    if (!hosted && !name.startsWith("laser_test_")) continue
    mem.fill(0, base)
    const args = hosted ? [
        slice(base, nodes, 32768),
        slice(base + 8, pool, 65536),
        slice(base + 16, output, 98304)
    ] : []
    if (f(...args, result) || mem[result] !== 1) throw new Error(name)
    count++
}
if (!count) throw new Error("No tests")
console.log(count, "Wasm tests passed")
