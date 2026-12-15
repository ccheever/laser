const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("page.wasm"))).exports
const base = api.memory.grow(1)*65536
const mem = Buffer.from(api.memory.buffer)
const b = fs.readFileSync("page.bin")
let n=0
for (let i=0; i<b.length; n++) {
    const bits=b.readUInt32LE(i)
    assert.equal(api.laser_plan_values_background(bits,base),0)
    assert.equal(mem[base],b[i+8])
    i+=65
    for (let j=0;j<5;j++) {
        i+=2+b[i+1]
        const code=b.readUInt32LE(i)
        i+=4+(code<=14?code:0)
    }
}
assert.equal(n,290)
console.log(n)
