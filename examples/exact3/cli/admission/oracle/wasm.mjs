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
const clearRead=()=>mem.fill(0,at(1),at(1)+32)
function read(bytes,limit,reply=0,count=0,cap=128,words=4){
    return call(k.laser_xcli_check_read(loan(0,bytes),BigInt(limit),reply,BigInt(count),
        slice(1,words),slice(2,cap),base+128))
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('editor.json'))){
    switch(kind){
    case 'id':{
        const [id,warn,expected]=v
        assert.equal(k.laser_xcli_check_id(loan(0,id),Number(warn),base+128),0)
        assert.equal(mem.readUInt32LE(base+128),expected)
        calls++
        break
    }
    case 'mode':{
        const [host,target,alias,flags,expected]=v
        const args=[loan(0,host),loan(1,target),loan(2,alias)]
        flags.forEach((b,i)=>mem.writeUInt32LE(b,at(3)+4*i))
        verify(dst=>k.laser_xcli_check(...args,slice(3,6),dst,base+128),expected)
        assert.equal(call(k.laser_xcli_check(...args,slice(3,5),slice(9,0),base+128)),-2)
        break
    }
    case 'path':{
        const [path,reply,expected]=v
        verify(dst=>k.laser_xcli_check_overlay(loan(0,"editor"),loan(1,path),reply,
            slice(3,512),dst,base+128),expected)
        break
    }
    case 'buffers':{
        const [s,expected]=v
        const input=loan(0,s),n=Buffer.byteLength(s)
        verify(dst=>k.laser_xcli_check_buffers(input,slice(3,n),dst,base+128),expected)
        if(n)assert.equal(call(k.laser_xcli_check_buffers(input,slice(3,n-1),slice(9,0),base+128)),-1)
        break
    }
    case 'read':{
        const [s,limit,err]=v
        clearRead()
        let pos=0,n=0
        for(let i=0;i<8;i++){
            const saved=Buffer.from(mem.subarray(at(1),at(1)+32))
            const op=read(s.slice(0,pos),limit,0,n)
            if(op===0){
                assert.equal(state(0),2)
                assert.equal(state(1),pos)
                assert.equal(state(3),err?2:0)
                if(err){
                    assert.equal(mem.toString('utf8',at(2),at(2)+state(2)),err)
                    saved.copy(mem,at(1))
                    assert.equal(read(s.slice(0,pos),limit,0,n,Buffer.byteLength(err)-1),-1)
                    assert.deepEqual(mem.subarray(at(1),at(1)+32),saved)
                }
                break
            }
            assert.equal(op,1)
            assert.equal(state(2),Math.min(65536,Number(limit)-pos+1))
            assert.ok(i<7)
            n=Math.min(1,state(2),s.length-pos)
            pos+=n
        }
        break
    }
    default:assert.fail(kind)
    }
}
for(const limit of [65533,65534,65535,65536,65537,16777216]){
    clearRead()
    assert.equal(read([],limit),1)
    assert.equal(state(2),Math.min(65536,limit+1))
    const before=Buffer.from(mem.subarray(at(1),at(1)+32))
    assert.equal(read([],limit,1),1)
    assert.deepEqual(mem.subarray(at(1),at(1)+32),before)
    assert.equal(read([],limit,2),0)
    assert.equal(state(3),1)
    assert.equal(read([],limit),-2)
}
clearRead()
assert.equal(read([],0,0,0,0,3),-1)
assert.equal(read([],0,1),-2)
assert.equal(read([1],0,0,1),-2)
assert.equal(read([],0),1)
assert.equal(read([],0,3),-2)
assert.equal(read([1],0,1,1),-2)
assert.equal(read([1,2],0,0,2),-2)
assert.equal(read([],0,0,1),-2)
assert.equal(read([1],0),-2)
assert.equal(call(k.laser_xcli_check_overlay(loan(0,''),loan(1,'x.contract'),3,slice(3,0),slice(9,0),base+128)),-2)
function admitBool(rc,want){
    assert.equal(rc,0)
    assert.equal(mem.readUInt8(base+128),Number(want))
    calls++
}
for(const [kind,...v] of JSON.parse(fs.readFileSync('admissions.json'))){
    switch(kind){
    case 'missing':{
        const [name,hint,p,count,r,e,g,expected]=v
        const key=loan(1,name)
        admitBool(k.laser_xcli_admit_guidance(key,Number(r),Number(e),base+128),g)
        verify(dst=>k.laser_xcli_admit(loan(0,"ios"),key,loan(2,hint),BigInt(count),
            Number(r),Number(e),Number(p),dst,base+128),expected)
        break
    }
    case 'style':{
        const [name,start,idx]=v
        for(const len of [0,1]){
            mem.writeBigUInt64LE(0n,at(1))
            assert.equal(k.laser_xcli_admit_style(loan(0,name),slice(1,len),base+128),0)
            assert.equal(mem.readUInt32LE(base+128),len?start:0)
            assert.equal(mem.readBigUInt64LE(at(1)),len?BigInt(idx):0n)
            calls++
        }
        break
    }
    case 'duplicate':{
        const [key,old,a,b,n,result]=v
        admitBool(k.laser_xcli_admit_duplicate(loan(0,key),loan(1,old),
            loan(2,a),loan(3,b),n,base+128),result)
        break
    }
    case 'finding':{
        const [files,rows,key,p,expected,ids]=v
        rows.forEach((v,i)=>mem.writeBigUInt64LE(BigInt(v),at(1)+8*i))
        const receive=(dst,n=ids.length,w=rows.length)=>
            k.laser_xcli_admit_finding(loan(0,files),slice(1,w),loan(2,'app.contract'),loan(3,'ios'),
                loan(4,'message'),loan(5,key),Number(p),slice(6,n),dst,base+128)
        verify(dst=>receive(dst),expected)
        ids.forEach((v,i)=>assert.equal(mem.readUInt32LE(at(6)+4*i),v))
        if(ids.length){
            assert.equal(call(receive(slice(9,2048),ids.length-1)),-1)
            assert.equal(call(receive(slice(9,2048),ids.length,rows.length-1)),-2)
            for(const offset of [0,8]){
                mem.writeBigUInt64LE(0xffffffffffffffffn,at(1)+offset)
                assert.equal(call(receive(slice(9,2048))),-2)
                mem.writeBigUInt64LE(BigInt(rows[offset/8]),at(1)+offset)
            }
        }
        break
    }
    default:assert.fail(kind)
    }
}
console.log(calls)
