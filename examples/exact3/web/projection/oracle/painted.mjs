import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
k.memory.grow(2)
const heap=(Number(k.__heap_base.value)+7)&~7
let calls=0
for(const line of readFileSync(process.argv[3],"utf8").trim().split("\n")) {
    const rows=JSON.parse(line)
    const expected=rows.pop()
    for(const cap of [0,expected.length-1,expected.length]) {
        let at=heap+168
        const memory=Buffer.from(k.memory.buffer)
        const ptrs=[...rows,...Array(4).fill(Array(256).fill(0)),Array(rows[13].length/7).fill(0),Array(cap).fill(0)].map((row,i)=>{
            const width=[1,9,10,11,12,14,15,16,17].includes(i)?8:i===8?1:4
            at=(at+7)&~7
            const addr=heap+8*i
            memory.writeUInt32LE(at,addr)
            memory.writeUInt32LE(row.length,addr+4)
            for(const word of row) {
                assert(Number.isSafeInteger(word))
                if(width===8) memory.writeBigUInt64LE(BigInt(word),at)
                else memory.writeUIntLE(word,at,width)
                at+=width
            }
            return addr
        })
        const dst=at-cap*4
        memory.fill(165,dst,at+1)
        assert.equal(k.laser_web_projection_painted(...ptrs,heap+160),0)
        const reply=Buffer.from(k.memory.buffer)
        assert.equal(reply.readBigInt64LE(heap+160),BigInt(expected.length))
        assert.equal(reply[at],165)
        if(cap<expected.length) assert(reply.subarray(dst,at).every(b=>b===165))
        else assert.deepEqual(expected.map((_,i)=>reply.readUInt32LE(dst+4*i)),expected)
        calls++
    }
}
console.log(calls)
