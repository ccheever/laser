import {readFileSync} from "node:fs"
import assert from "node:assert/strict"

const {instance}=await WebAssembly.instantiate(readFileSync("pages.wasm"))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(1)
const bytes=Buffer.from(k.memory.buffer)
const pool=ret+64
const data=pool+16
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
