const e = new WebAssembly.Instance(new WebAssembly.Module(require("fs").readFileSync(process.argv[2]))).exports
const p = e.memory.grow(1)*65536
let n = 0
for (const [name,f] of Object.entries(e)) {
    if (!name.startsWith("laser_test_")) continue
    new Uint8Array(e.memory.buffer)[p] = 0
    if (f(p) || new Uint8Array(e.memory.buffer)[p] !== 1) throw Error(name)
    n++
}
console.log(n)
