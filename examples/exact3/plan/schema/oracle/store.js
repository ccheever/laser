const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("rows.wasm"))).exports
const p = api.memory.grow(1)*65536
let count=0
for (const size of [0,1,6,7,8,28,33,35,70,700]) {
    const rows=Math.floor(size/7)
    for (const credit of [Math.max(0,rows*3-1),rows*3,rows*3+1]) {
        let mem=Buffer.from(api.memory.buffer)
        for (const [handle,start,n] of [[0,64,size],[8,800,3],[16,816,credit]]) {
            mem.writeUInt32LE(p+start,p+handle)
            mem.writeUInt32LE(n,p+handle+4)
        }
        mem.write("124",p+800)
        const source=Buffer.from(Array.from({length:size},(_,i)=>(i*37+123)&255))
        source.copy(mem,p+64)
        mem.fill(0xab,p+816,p+816+8*(credit+1))
        assert.equal(api.laser_plan_schema_rows_unpack(p,p+8,p+16,p+24),0)
        mem=Buffer.from(api.memory.buffer)
        const ok=credit>=rows*3
        assert.equal(mem.readUInt32LE(p+24),ok?rows:0xffffffff)
        assert.deepEqual(mem.subarray(p+64,p+64+size),source)
        for (let i=0;i<=credit;i++) {
            const field=i%3
            const offset=7*Math.floor(i/3)+(1<<field)-1
            const value=ok&&i<rows*3 ? BigInt(source.readUIntLE(offset,1<<field)) : 0xababababababababn
            assert.equal(mem.readBigUInt64LE(p+816+8*i),value)
        }
        count++
    }
}
console.log("store matched",count)
