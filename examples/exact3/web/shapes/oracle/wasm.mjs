import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
let calls=0
// Exercise the seam first in the mutation unit. An empty reference must
// not consume the first byte of a nonempty scheme. With an inclusive
// scan bound this produces a mismatch before the empty tail can loop.
if (process.argv[3]==="private") check(34,"0,1,0","0,0,4","68747470","53")
for (const line of readFileSync("oracle/vectors.tsv","utf8").replace(/\n$/,"").split("\n")) {
    const [op,a,e,t,want,length]=line.split("\t")
    assert.equal(+length,want.length/2)
    check(op,a,e,t,want)
    if (want.length) check(op,a,e,t,want.slice(2),-1)
    calls++
}
for (const line of readFileSync("oracle/refusals.tsv","utf8").trim().split("\n")){
    const [op,a,e,code,t]=line.split("\t")
    check(op,a,e,t??"","",+code)
}
check(42,"1,0,0,0,0,1,4,0,0","0,0,0","",Buffer.from("Elist is not a direct resource field path").toString("hex"))
if (process.argv[3]==="private") {
    assert.equal(k.laser_web_shapes_missing(base+32),0)
    assert.equal(Number(Buffer.from(k.memory.buffer).readBigInt64LE(base+32)),-3)
}
function check(op,a,e,t,want,code) {
    const words = s => s ? Uint32Array.from(s.split(","),Number) : new Uint32Array()
    const data = [words(a),words(e),Buffer.from(t,"hex"),Buffer.from(want,"hex")]
    const end = data.reduce((n,s)=>n+s.byteLength,base+80)
    if (end>k.memory.buffer.byteLength) k.memory.grow(Math.ceil((end-k.memory.buffer.byteLength)/65536))
    let mem = Buffer.from(k.memory.buffer)
    let cursor=base+64
    const args=data.map((s,i)=>{
        const p=base+i*8
        mem.writeUInt32LE(cursor,p)
        mem.writeUInt32LE(s.length,p+4)
        if (i<3) {
            Buffer.from(s.buffer,s.byteOffset,s.byteLength).copy(mem,cursor)
            cursor+=s.byteLength
        }
        return p
    })
    mem.fill(0xa5,cursor,end)
    assert.equal(k.laser_web_shapes_emit(+op,...args,base+32),0)
    mem=Buffer.from(k.memory.buffer)
    assert.equal(Number(mem.readBigInt64LE(base+32)),code??data[3].length,'operation '+op)
    if (!code) assert.deepEqual(mem.subarray(cursor,cursor+data[3].length),data[3],'operation '+op)
    assert.equal(mem[cursor+data[3].length],0xa5)
}
console.log(calls)
