const assert = require("node:assert/strict")
const fs = require("node:fs")
const bytes = fs.readFileSync("readers.bin")
const k = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("readers.wasm"))).exports
const heap = k.memory.grow(1)*65536
let offset=0, total=0
while(offset<bytes.length) {
    const [op,n,m,d,c,bad]=Array.from({length:6},(_,i)=>bytes.readUInt32LE(offset+4*i))
    offset+=24
    const base=heap+64
    const need=base+n+m-k.memory.buffer.byteLength
    if(need>0)k.memory.grow(Math.ceil(need/65536))
    const h=new Uint32Array(k.memory.buffer,heap,16)
    h.set([base,n,base+n,m,heap+32,3])
    new Uint8Array(k.memory.buffer,base,n+m).set(bytes.subarray(offset,offset+n+m))
    assert.equal(k.laser_cli_icon_guard(heap,heap+8,op,heap+16,heap+24),0)
    assert.equal(h[6],0)
    if (h[8]!==d || h[9]!==c || h[10]!==bad) {
        console.error("reader mismatch",total,"got",h[8],h[9],h[10],"expected",d,c,bad)
        process.exit(1)
    }
    total++
    offset+=n+m
}
console.log(total,"reader inputs matched")
