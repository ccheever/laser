import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkWritten(k){
    const base=k.memory.grow(1)*65536
    const mem=Buffer.from(k.memory.buffer)
    const at=i=>base+512+i*8192
    function slice(i,n){
        const ptr=base+8*i
        assert.ok(n<=8192)
        mem.writeUInt32LE(at(i),ptr)
        mem.writeUInt32LE(n,ptr+4)
        return ptr
    }
    let calls=0
    function check(code){assert.equal(code,0);calls++}
    function words(p,n){return Array.from({length:n},(_,i)=>mem.readUInt32LE(p+i*4))}
    const out=at(2),size=at(3)
    const examples=JSON.parse(fs.readFileSync('written.json'))
    examples.push([[],0xffffffff,0xffffffff],[[0,255],0,1])
    for(const [rev,lo,hi] of examples){
        const input=Buffer.from(rev)
        const n=rev.length+5
        const count=BigInt(lo)|(BigInt(hi)<<32n)
        input.copy(mem,at(0))
        for(const cap of [1,n-1,n]){
            mem.fill(0x66,at(1),at(1)+n+1)
            check(k.laser_xcli_written_store(1,slice(0,input.length),count,slice(1,cap),out))
            if(cap<n){
                assert.deepEqual(words(out,4),[1,0,0,1])
                assert.ok(mem.subarray(at(1),at(1)+n+1).every(v=>v===0x66))
            }else {
                assert.deepEqual(words(out,4),[1,lo,hi,n])
                assert.equal(mem.readUInt32LE(at(1)+1),rev.length)
                assert.deepEqual(mem.subarray(at(1)+5,at(1)+n),input)
                assert.equal(mem[at(1)],0x66)
                assert.equal(mem[at(1)+n],0x66)
                check(k.laser_xcli_written_size(out,size))
                assert.equal(mem.readBigUInt64LE(size),count)
            }
        }
    }
    return calls
}

if(process.argv[2]==='written'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('written.wasm'))
    console.log(checkWritten(k))
}
