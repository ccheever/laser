import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const [rows,traces]=JSON.parse(fs.readFileSync('formatted.json'))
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
for(const [args,expected] of rows){
    const inputs=args.slice(0,8).map((s,i)=>loan(i,s))
    const words=args[8]
    words.forEach((v,i)=>mem.writeUInt32LE(v,at(8)+4*i))
    const n=expected.length
    for(const cap of new Set([0,1,3,4,n-1,n,n+1])){
        mem.fill(0xcd,at(9),at(9)+cap+1)
        const len=call(k.laser_xcli_fmt(...inputs,slice(8,9),slice(9,cap),base+128))
        assert.equal(mem[at(9)+cap],0xcd)
        if(cap<n)assert.equal(len,-1)
        else{
            assert.equal(len,n)
            assert.deepEqual(mem.subarray(at(9),at(9)+n),Buffer.from(expected))
        }
    }
    assert.equal(call(k.laser_xcli_fmt(...inputs,slice(8,8),slice(9,n),base+128)),-2)
    mem.writeUInt32LE(7,at(8))
    assert.equal(call(k.laser_xcli_fmt(...inputs,slice(8,9),slice(9,n),base+128)),-2)
}
const state=i=>Number(mem.readBigUInt64LE(at(1)+8*i))
function step(len,r,c,cap=128,w=6){
    mem[at(2)+cap]=0xcd
    const op=call(k.laser_xcli_fmt_write(loan(0,"a"),19,BigInt(len),r,BigInt(c),slice(1,w),slice(2,cap),base+128))
    assert.equal(mem[at(2)+cap],0xcd)
    return op
}
for(const [n,steps,replies,counts,sibling,message,status,failure,taken] of traces){
    mem.fill(0,at(1),at(1)+48)
    let r=0,c=0,done=0,attempt=0
    for(const [i,want] of steps.entries()){
        const name='.a.exact-fmt.19.'+attempt
        const size=want===2?name.length:want===0?message.length:0
        if(size){
            const saved=Buffer.from(mem.subarray(at(1),at(1)+48))
            for(const cap of [0,1,size-1]){
                assert.equal(step(n,r,c,cap),-1)
                assert.deepEqual(mem.subarray(at(1),at(1)+48),saved)
            }
        }
        const op=step(n,r,c,size)
        assert.equal(op,want)
        assert.equal(state(2),done)
        if(op===2){
            assert.equal(state(1),attempt++)
            assert.equal(state(4),name.length)
            assert.equal(mem.toString('utf8',at(2),at(2)+size),name)
        }
        if(op===3)assert.equal(state(4),n-done)
        if(op===0){
            assert.deepEqual([0,1,3,4,5].map(state),[9,taken,status,size,failure])
            assert.equal(mem.toString('utf8',at(2),at(2)+size),message)
            assert.equal(step(n,0,0),-2)
        }
        r=replies[i]
        c=counts[i]
        done+=c
    }
}
const set=(i,n)=>mem.writeBigUInt64LE(BigInt(n),at(1)+8*i)
for(const [op,code,count] of [[0,1,0],[0,0,1],[2,0,1],[3,0,6],[3,2,1],[6,3,0],[7,4,0],[9,0,0]]){
    mem.fill(0,at(1),at(1)+48)
    set(0,op)
    assert.equal(step(5,code,count),-2)
}
mem.fill(0,at(1),at(1)+48)
assert.equal(step(5,0,0,128,5),-1)
set(2,6)
assert.equal(step(5,0,0),-2)
set(2,0)
set(1,1000)
assert.equal(step(5,0,0),-2)
console.log(calls)
