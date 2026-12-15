const fs = require("node:fs")
const id = process.argv[2]
const e = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(id + ".wasm"))).exports
const input = fs.readFileSync(id + ".in")
const expected = fs.readFileSync(id + ".out")
const base = Number(e.__heap_base.value)
const p = base + 32, q = p + input.length, r = q + expected.length + 1024
const work = 8 * 1024 * 1024
e.memory.grow(Math.ceil((r + work) / 65536))
const bytes = Buffer.from(e.memory.buffer)
input.copy(bytes,p)
// wasm32 passes each two-word C slice descriptor indirectly.
;[p,input.length,q,r-q,r,work].forEach((v,i)=>bytes.writeUInt32LE(v,base+4*i))
const status = e["laser_" + id + "_replay"](base,base+8,base+16,base+24)
const n = bytes.readUInt32LE(base+24)
if (status || !expected.equals(bytes.subarray(q,q+n))) throw Error(id + " status " + status + " length " + n)
let count = 0
for (let i = 0; i < input.length; ++count) {
    i += 20 + input.readUInt32LE(i+12) + input.readUInt32LE(i+16)
    if (i > input.length) throw Error("truncated frame")
}
console.log(id, count, "frames", n, "output bytes matched on wasm32")
