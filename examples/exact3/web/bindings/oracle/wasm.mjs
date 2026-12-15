import assert from "node:assert/strict"
import {readFileSync} from "node:fs"
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const scratch=k.memory.grow(4)*65536
const rows=JSON.parse(readFileSync("oracle/vectors.json"))
let calls=0
for (const [op,flags,source,result] of rows) {
    const input=Buffer.from(source)
    const answer=Buffer.from(result.Ok ?? result.Err)
    for (const capacity of answer.length ? [answer.length,answer.length-1] : [0]) {
        const base=scratch
        if (k.memory.buffer.byteLength<base+input.length+capacity+128)
            k.memory.grow(Math.ceil((input.length+capacity+128)/65536))
        const before=Buffer.from(k.memory.buffer)
        const dst=base+64+input.length
        const values=[base+64,input.length,base+32,1,dst,capacity]
        values.forEach((x,i)=>before.writeUInt32LE(x,base+i*4))
        before.fill(0xa5,base+32,dst+capacity+1)
        input.copy(before,base+64)
        assert.equal(k.laser_web_bindings_emit(op,flags,base,base+8,base+16,base+40),0)
        const after=Buffer.from(k.memory.buffer)
        const length=Number(after.readBigInt64LE(base+40))
        assert.equal(after[dst+capacity],0xa5)
        if (capacity<answer.length) assert.equal(length,-1)
        else {
            assert.equal(length,answer.length)
            assert.deepEqual(after.subarray(dst,dst+length),answer)
            assert.equal(after.readUInt32LE(base+32),result.Err===undefined ? 0 : 5)
        }
        calls++
    }
}
console.log(calls)
