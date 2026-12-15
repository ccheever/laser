const fs = require("node:fs"), assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("joined.wasm"))).exports
const heap = api.memory.grow(1)*65536
const a = new Uint32Array(api.memory.buffer, heap)
const lines = fs.readFileSync("extents.txt","utf8").trim().split("\n")
for(const line of lines) {
    const [digits,expected]=line.split(" ")
    a.set([heap+16,digits.length*11])
    for(let i=0;i<digits.length;i++) a[4+i*11]=Number(digits[i])
    assert.equal(api.laser_cs_view_end(heap,digits.length,heap+8),0)
    assert.equal(a[2],Number(expected))
}
console.log(lines.length,"wasm extents passed")
