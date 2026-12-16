import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkAsked(k) {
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
    function loan(i,raw){
        Buffer.from(raw).copy(mem,at(i))
        return slice(i,raw.length)
    }
    const s=at(4),out=at(5)
    let calls=0
    function check(code){assert.equal(code,0);calls++}
    function words(p,n){return Array.from({length:n},(_,i)=>mem.readUInt32LE(p+i*4))}
    for(const [input,want,raw,rows] of JSON.parse(fs.readFileSync('asked.json'))){
        const order=loan(0,input),names=loan(1,raw)
        const groups=slice(2,want.length)
        const files=slice(3,rows.length)
        check(k.laser_xcli_asked_open(order,groups,s))
        assert.deepEqual(words(s,3),[rows.length,0,4])
        for(const [i,row] of rows.entries()){
            const off=row[4]
            const end=mem.readUInt32LE(s+8)+8+mem.readUInt32LE(at(1)+off)
            check(k.laser_xcli_asked_get(s,order,files,i,out))
            assert.deepEqual(words(out,5),[...row.slice(0,4),0xffffffff])
            for(const [n,cap] of [[i,mem.readUInt32LE(s+8)],[i,end],[i+1,end-1],[i+1,end]]){
                const ok=n>i && cap===end
                const before=words(s,3)
                check(k.laser_xcli_asked_bind(s,order,names,off,slice(3,n),slice(2,cap),out))
                assert.equal(mem[out],Number(ok))
                if(!ok)assert.deepEqual(words(s,3),before)
            }
            check(k.laser_xcli_asked_get(s,order,files,i,out))
            assert.deepEqual(words(out,5),row)
        }
        assert.deepEqual(mem.subarray(at(2),at(2)+want.length),Buffer.from(want))
        assert.deepEqual(words(s,3),[rows.length,rows.length,want.length])
    }
    return calls
}

if(process.argv[2]==='asked'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('asked.wasm'))
    console.log(checkAsked(k))
}
