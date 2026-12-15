const fs = require("node:fs"), assert = require("node:assert/strict")
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2] || "joined.wasm"))).exports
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

// Exercise every captured request, with distinct slice loans. Return
// descriptors, backing storage and the ABI result occupy disjoint ranges.
const bytes=fs.readFileSync("calls.bin")
let cursor=0, count=0
function word() {const n=bytes.readUInt32LE(cursor);cursor+=4;return n}
function take(size) {
    const n=word()*size
    const b=bytes.subarray(cursor,cursor+n)
    cursor+=n
    return b
}
const region=Buffer.from(api.memory.buffer,heap)
while(cursor<bytes.length) {
    let at=128
    function loan(slot,unit,input) {
        const pos=at
        region.writeUInt32LE(heap+pos,slot*8)
        region.writeUInt32LE(input.length/unit,slot*8+4)
        input.copy(region,pos)
        at+=(input.length+7)&~7
        return pos
    }
    const op=word(), pos=word()
    const starts=[4,1,4,4,4,1,1].map((unit,i)=>loan(i,unit,take(unit)))
    starts.push(loan(7,1,Buffer.alloc(4096)),loan(8,4,Buffer.alloc(1024)))
    const args=starts.map((_,i)=>heap+i*8)
    assert.equal(api.laser_cs_view_step(op,pos,...args,heap+80),0)
    assert.equal(region.readUInt32LE(80),word(),String(count))
    assert.equal(region.readUInt32LE(84),word(),String(count))
    for (const i of [2,3,7,8]){
        const expected=take(i==7?1:4)
        assert.deepEqual(region.subarray(starts[i],starts[i]+expected.length),expected,String(count))
    }
    count++
}
assert.equal(cursor,bytes.length)
console.log(count,"wasm requests passed")
