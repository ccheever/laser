const bytes = require("fs").readFileSync(process.argv[2])
const api = new WebAssembly.Instance(new WebAssembly.Module(bytes)).exports
const slot = api.memory.grow(1)*65536
let n=0
for (const [name,test] of Object.entries(api)) {
    if (!name.startsWith('laser_test_')) continue
    const buf = new Uint8Array(api.memory.buffer)
    buf[slot]=0
    if(test(slot)!==0 || buf[slot]!==1) throw Error(name)
    n++
}
if(!n) throw Error("no wasm tests")
console.log(n)
