import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkOutcome(k){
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
    function write(p,values){values.forEach((value,i)=>mem.writeUInt32LE(value,p+i*4))}
    function words(p,n){return Array.from({length:n},(_,i)=>mem.readUInt32LE(p+i*4))}
    const s=at(4),item=at(5),out=at(6)
    const decisions=JSON.parse(fs.readFileSync('outcome.json'))
    check(k.laser_xcli_outcome_open(s))
    assert.deepEqual(words(s,2),[0,0])
    write(item,[0,0,0])
    mem.writeUInt32LE(0,at(1))
    check(k.laser_xcli_outcome_get(s,slice(2,0),item,slice(1,4),out))
    assert.deepEqual(words(out,6),[2,4,4,0,0,0])
    let p=0
    for(const [i,[tag,reason,raw,count]] of decisions.entries()){
        const n=raw.length
        ;[5,n,tag,reason,0,count].forEach((v,j)=>mem.writeBigUInt64LE(BigInt(v),at(0)+8*j))
        Buffer.from(raw).copy(mem,at(1))
        for(const cap of [p,p+n]){
            check(k.laser_xcli_outcome_save(s,slice(0,6),slice(1,n),slice(2,6*(i+1)),slice(3,cap),out))
            assert.equal(mem[out],Number(cap===p+n))
            if(cap===p+n)break
            assert.deepEqual(words(s,2),[i,p])
        }
        assert.deepEqual(words(s,2),[i+1,p+n])
        assert.deepEqual(mem.subarray(at(3)+p,at(3)+p+n),Buffer.from(raw))
        write(item,[i,i+1,0])
        check(k.laser_xcli_outcome_get(s,slice(2,6*(i+1)),item,slice(1,0),out))
        assert.deepEqual(words(out,6),[tag,reason,p,n,count,0])
        p+=n
    }
    write(item,[0,0,1])
    mem.writeUInt32LE(3,at(1)+1)
    check(k.laser_xcli_outcome_get(s,slice(2,6*decisions.length),item,slice(1,8),out))
    assert.deepEqual(words(out,6),[2,4,5,3,0,0])
    return calls
}

if(process.argv[2]==='outcome'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('outcome.wasm'))
    console.log(checkOutcome(k))
}
