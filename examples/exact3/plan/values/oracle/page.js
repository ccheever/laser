const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("page.wasm"))).exports
const base = api.memory.grow(1)*65536
const mem = Buffer.from(api.memory.buffer)
const b = fs.readFileSync("page.bin")
// wasm32 passes each by-value slice through a pointer to its two words.
function slice(at, ptr, len) {
    mem.writeUInt32LE(ptr,at)
    mem.writeUInt32LE(len,at+4)
    return at
}
const fields = slice(base+8,base+32,14)
const dst = slice(base+16,base+96,14)
let n=0
for (let i=0; i<b.length; n++) {
    const bits=b.readUInt32LE(i)
    assert.equal(api.laser_plan_values_background(bits,base),0)
    assert.equal(mem[base],b[i+8])
    assert.equal(api.laser_plan_values_unpack(bits,fields,base),0)
    assert.equal(mem[base],1)
    assert.deepEqual(mem.subarray(base+32,base+88),b.subarray(i+9,i+65))
    assert.equal(api.laser_plan_values_pack(fields,base),0)
    assert.equal(mem.readUInt32LE(base),b.readUInt32LE(i+4))
    i+=65
    for (let j=0;j<5;j++) {
        const query=b[i], len=b[i+1]
        const name=slice(base+24,base+128,len)
        b.copy(mem,base+128,i+2,i+2+len)
        i+=2+len
        const code=b.readUInt32LE(i)
        assert.equal(api.laser_plan_values_answer(bits,query,name,dst,base),0)
        assert.equal(mem.readUInt32LE(base),code)
        if (code<=14) assert.deepEqual(mem.subarray(base+96,base+96+code),b.subarray(i+4,i+4+code))
        i+=4+(code<=14?code:0)
    }
}
assert.equal(n,290)
console.log(n)
