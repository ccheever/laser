import assert from 'node:assert/strict'
import fs from 'node:fs'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const raw=fs.readFileSync(new URL('rows.bin',import.meta.url))
const base=k.memory.grow(4)*65536
const memory=Buffer.from(k.memory.buffer)
const address=i=>base+1024+65536*i
function slice(i,len) {
    const ptr=base+i*8
    memory.writeUInt32LE(address(i),ptr)
    memory.writeUInt32LE(len,ptr+4)
    return ptr
}
let calls=0,pos=0
const get=()=>{const n=raw.readUInt32LE(pos);pos+=4;return n}
const take=()=>{const n=get();const s=raw.subarray(pos,pos+n);pos+=n;return s}
function probe(size,i,query,cap,expected){
    memory.fill(0xcd,address(2),address(2)+cap+1)
    const rc=k.laser_xcli_fix_probe(slice(0,size),i,query,slice(2,cap),base+40)
    assert.equal(rc,0)
    const n=Number(memory.readBigInt64LE(base+40))
    assert.equal(memory[address(2)+cap],0xcd)
    assert.equal(n,typeof expected==='number'?expected:expected.length)
    if(n>0&&query!==3)assert.deepEqual(memory.subarray(address(2),address(2)+n),expected)
    calls++
}
memory.fill(0,address(0),address(0)+8)
probe(8,0,0,0,0)
while(pos<raw.length){
    const dry=get(), data=take(), want=take()
    const count=data.readUInt32LE(data.readUInt32LE(0))
    const slots=5+4*count
    data.copy(memory,address(0))
    function check(query,cap,w,expected) {
        memory.fill(0xcd,address(1),address(1)+512)
        memory.fill(0xcd,address(2),address(2)+want.length+1)
        const rc=k.laser_xcli_fix_rows(slice(0,data.length),dry,query,slice(1,w),slice(2,cap),base+40)
        assert.equal(rc,0)
        const n=Number(memory.readBigInt64LE(base+40))
        assert.equal(memory[address(2)+cap],0xcd)
        assert.equal(memory[address(1)+4*w],0xcd)
        calls++
        if(typeof expected==='number'){assert.equal(n,expected);return}
        assert.equal(n,expected.length)
        assert.deepEqual(memory.subarray(address(2),address(2)+n),expected)
    }
    if(count){
        const head=data.readUInt32LE(data.readUInt32LE(0)+4)
        memory.writeUInt32LE(4,address(0)+head+8)
        check(1,want.length,slots,-1)
        data.copy(memory,address(0))
    }
    check(0,want.length,slots-1,-1)
    check(0,want.length,slots,want)
    check(8,want.length,slots,-2)
    const a=20+4*(want.readUInt32LE(16)+count)
    const b=a+4+want.readUInt32LE(a),c=b+4+want.readUInt32LE(b)
    let end=c+4
    for(let i=0;i<want.readUInt32LE(c);i++){
        for(let j=0;j<2;j++)end+=4+want.readUInt32LE(end)
        end+=8
    }
    const parts=[want,want.subarray(0,a),want.subarray(a,b),want.subarray(b,c),want.subarray(c,end)]
    for(let j=0;j<3;j++){
        const size=4+want.readUInt32LE(end)
        parts.push(want.subarray(end,end+size))
        end+=size
    }
    assert.equal(end,want.length)
    const json=JSON.parse(parts[2].subarray(4))
    for(const [i,item] of json.items.entries()){
        if(item.reason?.id==='fix.edit-invalid'){
            const row=data.readUInt32LE(data.readUInt32LE(0)+4+i*4)
            const title=data.readUInt32LE(row+36)
            probe(data.length,i,3,0,2)
            for(const field of [row+28,row+32,title+4]){
                memory[address(0)+field]^=1
                probe(data.length,i,3,0,0)
                data.copy(memory,address(0))
            }
        }
        for(const [query,value] of [[1,item.reason],[2,item.file]]){
            const bytes=Buffer.from(JSON.stringify(value))
            probe(data.length,i,query,bytes.length,bytes)
            probe(data.length,i,query,bytes.length-1,-1)
        }
    }
    const last=parts[2].lastIndexOf(Buffer.from('"file":'))
    if(last>=0)check(2,last+8,slots,-1)
    for(const [q,part] of parts.entries()){
        for(const n of [0,part.length-1]) check(q,n,slots,-1)
        check(q,part.length,slots,part)
    }
}
assert.equal(pos,raw.length)

for(const [tag,word] of ['applied','would-apply','skipped','failed',null].entries()){
    const size=word?.length??0
    for(const len of new Set([size,Math.max(0,size-1),16])){
        memory.fill(0xcd,address(2),address(2)+18)
        const rc=k.laser_xcli_fix_class(tag,slice(2,len),base+40)
        assert.equal(rc,0)
        const want=tag===4?-2:len<size?-1:((tag>=2?4294967296:0)+size)
        assert.equal(Number(memory.readBigInt64LE(base+40)),want)
        if(want>0)assert.equal(memory.subarray(address(2),address(2)+size).toString(),word)
        assert.equal(memory[address(2)+len],0xcd)
        calls++
    }
}
console.log(calls)
