// Exercise the delivery provider and all three presentation scopes on Wasm.
import assert from "node:assert/strict"
import {readFileSync} from "node:fs"
const {instance}=await WebAssembly.instantiate(readFileSync("content.wasm"))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(1)
const mem=Buffer.from(k.memory.buffer)
const result=ret+64
let at=ret+128
function span(data,width=1) {
    const ptr=at
    mem.writeUInt32LE(ptr+8,ptr)
    mem.writeUInt32LE(data.length/width,ptr+4)
    data.copy(mem,ptr+8)
    at+=8+Math.ceil(data.length/8)*8
    return ptr
}
function fnv(s){
    let h=14695981039346656037n
    for(const b of Buffer.from(s)) h=BigInt.asUintN(64,(h^BigInt(b))*1099511628211n)
    return h
}
let calls=0
function call(fn,...args){
    assert.equal(fn(...args,ret),0)
    calls++
    return mem.readUInt32LE(ret)
}
const name=span(Buffer.from("Style"))
const key=span(Buffer.from("clear"))
const keys=span(Buffer.from("\x05\0\0\0clear"))
const missing=span(Buffer.from("Clear"))
const short=span(Buffer.alloc(3))
const table=Buffer.alloc(48)
table.writeBigUInt64LE(fnv("Style"),0)
table.writeBigUInt64LE(fnv("clear"),8)
table.writeBigUInt64LE(4n,32)
table.writeBigUInt64LE(12n,40)
const directory=span(table,8)
for(const line of readFileSync("vectors","utf8").split("\n")){
    if(!line.startsWith("bake ")) continue
    const [,digest,value]=line.split(" ")
    const payload=Buffer.alloc(4)
    payload.writeUInt32LE(Number(value))
    const data=span(payload)
    const provider=call(k.laser_gc_content_provider,1,1,1,1)
    assert.equal(provider,2)
    assert.equal(call(k.laser_gc_content_provider,1,1,1,0),0)
    assert.equal(call(k.laser_gc_authoring_look_bake,BigInt(digest),0n,1,1),0)
    assert.equal(call(k.laser_gc_authoring_look_bake,BigInt(digest),0n,1,0),752)
    for(const [fn,flags] of [[k.laser_gc_global_out_look_row,[1]],
                              [k.laser_gc_out_look_row,[1]],[k.laser_gc_view_tick_look_row,[]]]){
        for(const spelling of [key,missing]){
            assert.equal(fn(directory,name,spelling,keys,...flags,result),0)
            calls++
            const code=mem.readUInt32LE(result+16)
            assert.equal(code,spelling===key?0:751)
            assert.equal(mem.readUInt32LE(result+20),0)
            assert.equal(call(k.laser_gc_content_read_request,provider,result,data),code===0?1:0)
            assert.equal(call(k.laser_gc_content_read_request,provider,result,short),0)
            assert.equal(call(k.laser_gc_content_read_complete,code,0),751)
            assert.equal(call(k.laser_gc_content_read_complete,code,1),code)
            if(code===0){
                assert.equal(mem.readUInt32LE(result+28),12)
                assert.equal(mem.readUInt32LE(result+36),4)
                assert.equal(mem.readUInt32LE(mem.readUInt32LE(data)+mem.readUInt32LE(result+32)),Number(value))
            }
        }
    }
}
assert.ok(calls>0)
console.log(calls)
