import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(2)*65536, mem=Buffer.from(k.memory.buffer)
const at=i=>base+512+8192*i
let calls=0
function slice(i,n){
    const ref=base+i*8
    mem.writeUInt32LE(at(i),ref)
    mem.writeUInt32LE(n,ref+4)
    return ref
}
function loan(i,s){
    const b=Buffer.from(s)
    assert.ok(b.length<=8192)
    b.copy(mem,at(i))
    return slice(i,b.length)
}
function call(rc) {
    assert.equal(rc,0)
    ++calls
    return Number(mem.readBigInt64LE(base+128))
}
function verify(fn,answer){
    const size=answer.length
    for(const cap of new Set([0,Math.max(size-1,0),size,size+1])){
        mem[at(9)+cap]=0xcd
        const n=call(fn(slice(9,cap)))
        assert.equal(n,cap<size?-1:size)
        if(n>0)assert.deepEqual(mem.subarray(at(9),at(9)+size),Buffer.from(answer))
        assert.equal(mem[at(9)+cap],0xcd)
    }
}
for (const [kind,s,answer] of JSON.parse(fs.readFileSync('verify.json'))){
    assert.ok(answer.length<8191)
    const inp=loan(0,s), n=Buffer.byteLength(s)
    if (kind==='argv'){
        verify(dst=>k.laser_xcli_replay(inp,slice(1,n),dst,base+128),answer)
        if(n) assert.equal(call(k.laser_xcli_replay(inp,slice(1,n-1),slice(9,8192),base+128)),-1)
    }else for (const fn of [k.laser_xcli_verify,k.laser_xcli_wait]){
        verify(dst=>fn(inp,slice(1,n),slice(2,n),dst,base+128),answer)
        for (let i=0;i<2;i++)
            assert.equal(call(fn(inp,slice(1,n-i),slice(2,n-1+i),slice(9,8192),base+128)),-1)
    }
}
console.log(calls)
