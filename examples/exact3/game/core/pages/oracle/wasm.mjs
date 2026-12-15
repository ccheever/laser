import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {instance}=await WebAssembly.instantiate(readFileSync("pages.wasm"))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(1)
const bytes=Buffer.from(k.memory.buffer)
const pool=ret+64
const data=pool+16
const vectors=readFileSync('index.bin')
bytes.writeUInt32LE(data,pool)
bytes.writeUInt32LE(1444,pool+4)
function call(name,...args){
    assert.equal(k['laser_gc_'+name](pool,...args,ret),0,name)
    return bytes.readBigUInt64LE(ret)
}
let steps=0
for(let offset=0;offset<vectors.length;offset+=2736){
    bytes.fill(0,data,data+1444*8)
    const h=call('paged_map_new')
    let held=0n
    for(let i=0;i<112;i++){
        if(i===32||i===68){
            if(held!==0n)call('pages_release',held)
            held=call('paged_map_clone',h)
        }
        const read=n=>vectors.readUInt32LE(offset+i*24+4*n)
        call('pages_edit',h,read(0),BigInt(read(1)),i)
        const found=read(2)!==0xffffffff
        assert.equal(bytes.readUInt32LE(ret+12),Number(found))
        if(found)assert.equal(bytes.readUInt32LE(ret+8),read(2))
        assert.equal(bytes.readUInt32LE(ret+16),read(3))
        assert.equal(call('paged_map_len',h),BigInt(read(4)))
        call('paged_map_depth',h)
        assert.equal(bytes.readUInt32LE(ret),read(5))
        steps++
    }
    call('pages_release',held)
    call('pages_release',h)
    assert.equal(bytes.readBigUInt64LE(data),bytes.readBigUInt64LE(data+16))
}
assert.equal(steps,672)
console.log(steps,'wasm32 edits matched')

// Check both sides of the stream command precondition at the ABI.
const stored=data, query=data+16
bytes.fill(0,stored,query+16)
for(const i of [stored,query]) bytes.writeUInt32LE(2,i)
bytes.writeInt32LE(-1,stored+8)
for(const command of [0,1,2,3,4,0xffffffff]){
    const rc=k.laser_gc_pages_key_reply(command,stored,query,ret)
    if(command===0||command>3)assert.notEqual(rc,0)
    else{
        assert.equal(rc,0)
        assert.equal(bytes.readUInt32LE(ret),command===2?2:1)
    }
}
