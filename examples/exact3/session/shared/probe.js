const fs = require("node:fs")
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const p = k.memory.grow(1) * 65536
const words = new Uint32Array(k.memory.buffer, p, 17)
words.set([p + 16, 4])
for (const name of ["laser_ses_probe_paths", "laser_ses_probe_rank"]) {
    words[16] = 0
    const status = k[name](p, p + 64)
    if (status || words[16] !== 1 || words.slice(4, 12).join() !== "0,1,1,4,5,1,6,0")
        throw Error(name + " failed")
}
if (k.laser_ses_probe_index_contract(p, 2, p + 64) !== 4)
    throw Error("Oversized source index accepted")
