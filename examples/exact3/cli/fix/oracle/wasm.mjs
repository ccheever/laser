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
    check(0,want.length,slots-1,-1)
    check(0,want.length,slots,want)
    check(5,want.length,slots,-2)
    const a=20+4*(want.readUInt32LE(16)+count)
    const b=a+4+want.readUInt32LE(a),c=b+4+want.readUInt32LE(b)
    const parts=[want,want.subarray(0,a),want.subarray(a,b),want.subarray(b,c),want.subarray(c)]
    for(const [q,part] of parts.entries()){
        for(const n of [0,part.length-1]) check(q,n,slots,-1)
        check(q,part.length,slots,part)
    }
}
assert.equal(pos,raw.length)
console.log(calls)
