import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkProjection(k) {
    const p=k.memory.grow(3)*65536, src=p+65536, dst=p+131072
    const m=Buffer.from(k.memory.buffer)
    let calls=0
    const ok=rc=>{assert.equal(rc,0);calls++}
    const get=i=>m.readUInt32LE(i)
    const view=(i,a,n)=>{m.writeUInt32LE(a,i);m.writeUInt32LE(n,i+4);return i}
    function check(input,cap,expected){
        assert.ok(input.length<=65536 && cap<65536)
        input.copy(m,src)
        m[dst+cap]=247
        ok(k.laser_xcli_fix_value(view(p,src,input.length),view(p+8,dst,cap),p+16))
        assert.equal(m[dst+cap],247)
        const n=Number(m.readBigInt64LE(p+16))
        if(typeof expected==='number') assert.equal(n,expected)
        else {
            assert.equal(n,expected.length)
            assert.deepEqual(m.subarray(dst,dst+n),expected)
        }
    }
    for(const row of JSON.parse(fs.readFileSync('projection.json'))){
        const [packet,input,want]=row.map(a=>Buffer.from(a))
        for(const cap of [0,3,4,7,want.length-1])check(input,cap,-1)
        check(input,want.length,want)
        if(!packet.length)continue
        packet.copy(m,src)
        ok(k.laser_xcli_fix_counts(view(p,src,16),p+16))
        assert.deepEqual(m.subarray(p+16,p+32),packet.subarray(0,16))
        let at=20
        while(at<packet.length){
            const count=get(src+at),end=at+4+count*4
            ok(k.laser_xcli_fix_row(view(p,src,packet.length),at,p+16))
            assert.deepEqual([16,20,24,28].map(i=>get(p+i)),[get(src+at+4),at+4,count,end])
            at=end
        }
        assert.equal(at,packet.length)
    }
    // The tag and length fit, but the decoded string needs one more byte.
    check(Buffer.from('"a"'),8,-1)
    for(const input of ['-1','1.0','4294967296','[','x'])check(Buffer.from(input),64,-2)
    for(const input of ['""','0','false','null']){
        const n=input.length>1 && input!=='""'?4:8
        for(let cap=0;cap<n;cap++)check(Buffer.from(input),cap,-1)
    }
    return calls
}

if(process.argv[2]==='projection'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('projection.wasm'))
    console.log(checkProjection(k))
}
