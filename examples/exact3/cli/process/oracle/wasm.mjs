import fs from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(fs.readFileSync('manual.wasm'))
const base=k.memory.grow(16)*65536
const mem=Buffer.from(k.memory.buffer)
const raw=fs.readFileSync(new URL('render.bin',import.meta.url))
const addrs=[1,2,6,8,9,10].map(i=>base+i*65536)
function view(i,len){
    const ptr=base+i*8
    mem.writeUInt32LE(addrs[i],ptr)
    mem.writeUInt32LE(len,ptr+4)
    return ptr
}
let pos=0,calls=0
function field(){
    const n=raw.readUInt32LE(pos)
    pos+=4+n
    return raw.subarray(pos-n,pos)
}
function run(g,n,want,stage=4096,stack=192,t=32768,b=131072) {
    g.copy(mem,addrs[0])
    mem[addrs[5]+n]=249
    const rc=k.laser_xcli_render(view(0,g.length),view(1,t),view(2,b),view(3,stack),
        view(4,stage),view(5,n),base+64)
    calls++
    assert.equal(rc,0)
    assert.equal(mem[addrs[5]+n],249)
    const size=Number(mem.readBigInt64LE(base+64))
    if(typeof want==='number')assert.equal(size,want)
    else{
        assert.equal(size,want.length)
        assert.deepEqual(mem.subarray(addrs[5],addrs[5]+size),want)
    }
}
while(pos<raw.length){
    const g=field(),want=field(),n=want.length
    assert.ok(g.length<4096 && n<4096)
    run(g,n,want)
    for(const cap of [0,1,2,n>>1,n-1])run(g,cap,-1)
    run(g,n,-1,1)
    run(g,n,-1,4096,2)
    if(g.readUInt32LE(g.readUInt32LE(20))){
        run(g,n,-1,4096,192,0)
        run(g,n,-1,4096,192,32768,0)
    }
    run(g.subarray(0,47),n,-2)
    for(const at of [0,16,20,24,28,32,36,40,44]){
        const short=Buffer.from(g)
        short.writeUInt32LE(0xffffffff,at)
        run(short,n,-2)
    }
}
console.log(calls)
