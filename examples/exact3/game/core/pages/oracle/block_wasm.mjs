// The typed payloads stay in the caller. The Wasm owner must issue the
// same page, copy, trim and release decisions as the retained row replay.
import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {instance}=await WebAssembly.instantiate(readFileSync("pages.wasm"))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(1)
const bytes=Buffer.from(k.memory.buffer)
const loan=ret+64
const data=loan+16
const words=4+72*64
bytes.writeUInt32LE(data,loan)
bytes.writeUInt32LE(words,loan+4)
function call(name,...args){
    assert.equal(k["laser_gc_pages_"+name](loan,...args,ret),0,name)
    return bytes.readBigUInt64LE(ret)
}
const field=i=>bytes.readUInt32LE(ret+4*i)
let edits=0
for(const [size,width] of [[128n,512],[129n,64]]){
    bytes.fill(0,data,data+8*words)
    const h=call("blocks_new",size)
    assert.notEqual(h,0n)
    for(let i=0;i<32*width;i++){
        call("block_write",h,i,1)
        assert.equal(field(0),i && i%width===0 ? 2:1)
        assert.equal(field(1),Math.floor(i/width))
        assert.equal(field(2),i%width)
        assert.equal(field(3),width)
        edits++
    }
    assert.equal(k.laser_gc_paged_map_clone(loan,h,ret),0)
    const retained=bytes.readBigUInt64LE(ret)
    assert.notEqual(retained,0n)
    call("block_write",h,32*width,1)
    assert.equal(field(0),2)
    call("block_at",retained,32*width)
    assert.equal(field(0),0)
    call("block_write",h,width-1,0)
    assert.equal(field(0),3)
    call("block_write",h,32*width,2)
    assert.equal(field(5),1)
    edits+=3
    assert.equal(call("blocks_drop",retained),2n)
    assert.equal(call("blocks_drop",h),33n)
    assert.equal(bytes.readBigUInt64LE(data),bytes.readBigUInt64LE(data+16))
}
assert.equal(edits,18438)
console.log(edits,"wasm32 row edits matched")
