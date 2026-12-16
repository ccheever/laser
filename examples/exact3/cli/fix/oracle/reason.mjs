import assert from 'node:assert/strict'
import fs from 'node:fs'

export function checkReason(k){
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
    function words(p,n){return Array.from({length:n},(_,i)=>mem.readUInt32LE(p+i*4))}
    function string(bytes){
        const b=Buffer.alloc(bytes.length+4)
        b.writeUInt32LE(bytes.length)
        Buffer.from(bytes).copy(b,4)
        return b
    }
    const out=at(4)
    for(const [name,text,title,category,severity] of JSON.parse(fs.readFileSync('reason.json'))){
        const inputs=[name,text,title]
        const args=inputs.map((x,i)=>{
            Buffer.from(x).copy(mem,at(i))
            return slice(i,x.length)
        })
        const want=Buffer.concat(inputs.map(string))
        const end=1+want.length
        for(const [pos,cap] of [[1,1],[1,end-1],[1,end]]){
            mem.fill(0x66,at(3),at(3)+end+1)
            check(k.laser_xcli_reason_store(pos,...args,category,severity,slice(3,cap),out))
            if(cap<end) {
                assert.deepEqual(words(out,6),[1,1,1,0,0,1])
                assert.ok(mem.subarray(at(3),at(3)+end+1).every(v=>v===0x66))
            } else {
                assert.deepEqual(words(out,6),[1,5+name.length,9+name.length+text.length,category,severity,end])
                assert.deepEqual(mem.subarray(at(3)+1,at(3)+end),want)
                assert.equal(mem[at(3)],0x66)
                assert.equal(mem[at(3)+end],0x66)
            }
        }
    }
    return calls
}

if(process.argv[2]==='reason'){
    const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('reason.wasm'))
    console.log(checkReason(k))
}
