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
for(const [label,bits,phase,age,has,code,reason,remedy,answer] of JSON.parse(fs.readFileSync('update.json'))){
    const args=[loan(1,code),loan(2,reason),loan(3,remedy)]
    const info=[...Array.from({length:6},(_,i)=>bits>>i&1),phase,age,has]
    info.forEach((v,i)=>mem.writeUInt32LE(v,at(0)+4*i))
    const update=(dst,n=9)=>k.laser_xcli_update(slice(0,n),...args,dst,base+128)
    verify(dst=>update(dst),answer)
    assert.equal(call(update(slice(9,8192),8)),-2,label)
    mem.writeUInt32LE(3,at(0)+24)
    assert.equal(call(update(slice(9,8192))),-2,label)
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('why.json'))){
    const expected=v.pop()
    if(kind==='revision'){
        const [root,src,installed,compiled,data,phase]=v
        const request=(dst,reply=phase)=>k.laser_xcli_revision(loan(0,root),loan(1,src),loan(2,data),Number(installed),Number(compiled),reply,dst,base+128)
        verify(dst=>request(dst),expected)
        assert.equal(call(request(slice(9,512),3)),-2)
    }else if(kind==='route'){
        const [s,h,p]=v
        verify(dst=>k.laser_xcli_why(loan(0,s),Number(h),Number(p),dst,base+128),expected)
    }else{
        const [s,answer,ok]=v
        const finish=(dst,pack=2048,text=2048)=>k.laser_xcli_why_result(loan(0,s),loan(1,answer),Number(ok),slice(2,pack),slice(3,text),dst,base+128)
        verify(dst=>finish(dst),expected)
        if(ok){
            assert.equal(call(finish(slice(9,4096),0)),-1)
            assert.equal(call(finish(slice(9,4096),2048,0)),-1)
        }
    }
}
console.log(calls)
