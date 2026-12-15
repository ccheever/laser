const fs = require("node:fs")
const assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("wire.wasm"))).exports
const p = api.memory.grow(1)*65536
const mem = Buffer.from(api.memory.buffer)
const input = JSON.parse(fs.readFileSync("format.json", "utf8"))
const widths = {bool:1,u8:1,enum:1,u16:2,range:8,bytes:8,code:8,f64:8}
function loan(handle, start, n) {
    mem.writeUInt32LE(start,handle)
    mem.writeUInt32LE(n,handle+4)
}
let count=0
for (const t of input.tables) {
    const fields=t.fields.map(f=>widths[f.codec.split(":")[0]]??4)
    const bytes=fields.reduce((a,b)=>a+b,0)
    loan(p,p+100,bytes*2)
    loan(p+8,p+700,fields.length)
    loan(p+16,p+800,fields.length)
    mem.write(fields.join(""),p+700)
    for (let i=0;i<bytes*2;i++) mem[p+100+i]=(i*61+13)&255
    for (const index of [0,1,2,0xffffffff]) {
        mem.fill(0xff,p+800,p+800+8*fields.length)
        assert.equal(api.laser_plan_schema_wire_row(p,p+8,index,p+16,p+32),0)
        assert.equal(mem[p+32],Number(index<2))
        let offset=0
        fields.forEach((width,i)=>{
            let want=0xffffffffffffffffn
            if(index<2){
                want=0n
                for(let j=width-1;j>=0;j--) want=want*256n+BigInt(mem[p+100+bytes*index+offset+j])
            }
            assert.equal(mem.readBigUInt64LE(p+800+8*i),want,t.name)
            offset+=width
        })
        count++
    }
}
console.log("wire matched",count)
