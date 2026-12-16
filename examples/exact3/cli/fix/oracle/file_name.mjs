import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkNames(k){
    const size=0x1000000
    const start=k.memory.grow(516)*65536
    const m=Buffer.from(k.memory.buffer)
    const src=start+256, dst=src+size+256, result=start+64
    let calls=0
    function slice(i,ptr,n) {
        const addr=start+8*i
        m.writeUInt32LE(ptr,addr)
        m.writeUInt32LE(n,addr+4)
        return addr
    }
    function same(pos){
        return [0,4,8].map(off=>m.readUInt32LE(pos+off))
    }
    function invoke(code,expected){
        assert.equal(code,0)
        assert.deepEqual(same(result),expected)
        calls++
    }
    for(const [at,a,b] of [[0,0,0],[1,3,0],[2,0,4],[3,5,9],[8,255,256],[8,65536,12],[9,size+1,5]]){
        m.fill(0x9f,src,src+a)
        m.fill(0x78,src+a,src+a+b)
        const end=at+8+a+b
        const row=[at,at+4+a,end]
        const absent=[at,at,at]
        for(const cap of [at,end-1,end,end+1]){
            m.fill(0xfa,dst,dst+end+2)
            invoke(k.laser_xcli_fix_name_store(at,slice(0,src,a),slice(1,src+a,b),slice(2,dst,cap),result),cap<end?absent:row)
            assert.equal(m[dst+cap],0xfa)
            if(cap<end){
                assert.equal(m[dst+at],0xfa)
                continue
            }
            assert.equal(m.readUInt32LE(dst+at),a)
            assert.equal(m.readUInt32LE(dst+at+4+a),b)
            assert.ok(m.subarray(dst+at+4,dst+at+4+a).equals(m.subarray(src,src+a)))
            assert.ok(m.subarray(dst+at+8+a,dst+end).equals(m.subarray(src+a,src+a+b)))
            for(const n of [0,at,end-1,end,cap])
                invoke(k.laser_xcli_fix_name_load(slice(0,dst,n),at,result),n>=end?row:absent)
        }
    }
    return calls
}

if(process.argv[2]==='names'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('file_name.wasm'))
    console.log(checkNames(k))
}
