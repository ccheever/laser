import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkNormalize(k) {
    const base=k.memory.grow(9)*65536,m=Buffer.from(k.memory.buffer)
    const addr=i=>base+65536*(i+1)
    function view(i,n) {
        const at=base+i*8
        m.writeUInt32LE(addr(i),at)
        m.writeUInt32LE(n,at+4)
        return at
    }
    let calls=0
    const status=base+64
    function check(rc) {
        calls++
        assert.equal(rc,0)
        return Number(m.readBigInt64LE(status))
    }
    // A trailing space lets the parsed bytes fit in less space than
    // the source. Even then the advertised scratch lengths are required.
    m.write('[] ',addr(0))
    const limited=(b,z,stack,cap)=>check(k.laser_xcli_fix_normalize(
        view(0,3),view(1,b),view(2,16),view(3,z),view(4,stack),view(5,cap),status))
    assert.equal(limited(2,3,5,6),-1)
    assert.equal(limited(3,2,5,6),-1)
    assert.equal(limited(3,3,5,6),6)
    assert.equal(limited(3,3,5,4),-1)
    m.write('123',addr(0))
    assert.equal(limited(3,3,5,4),-2)
    assert.equal(limited(3,3,5,3),-1)
    for (const [raw,index,want] of JSON.parse(fs.readFileSync('normalize.json'))) {
        const input=Buffer.from(raw),n=input.length
        assert.ok(n<=1023)
        input.copy(m,addr(0))
        const call=(cap,stack=640)=>{
            m[addr(5)+cap]=187
            const rc=check(k.laser_xcli_fix_normalize(view(0,n),view(1,n),view(2,n*4+4),
                view(3,n),view(4,stack),view(5,cap),status))
            assert.equal(m[addr(5)+cap],187)
            return rc
        }
        assert.equal(call(3),-1)
        assert.equal(call(4096,4),-1)
        const size=call(4096)
        assert.ok(size>=4 && size<=4096)
        assert.equal(call(size),size)
        assert.equal(m.readUInt32LE(addr(5)),index)
        const answer=m.subarray(addr(5)+4,addr(5)+size)
        if(index!==4294967295)assert.deepEqual(answer,Buffer.from(want))
        else {
            answer.copy(m,addr(0))
            const got=check(k.laser_xcli_fix_decode(view(0,answer.length),20,view(2,4096),
                view(1,4096),view(3,4096),status))
            assert.equal(got,want.length)
            assert.deepEqual(m.subarray(addr(3),addr(3)+got),Buffer.from(want))
            input.copy(m,addr(0))
        }
        for(let cap=4;cap<size;cap++)assert.equal(call(cap),-1)
    }
    return calls
}
if(process.argv[2]==='sample'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
    console.log(checkNormalize(k))
}
