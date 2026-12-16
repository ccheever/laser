// Allocate host descriptors in a new page above the library's static data.
// Each entry can grow Wasm memory while reserving the private arenas.
import assert from "node:assert/strict"
import {readFileSync} from "node:fs"
const {instance}=await WebAssembly.instantiate(readFileSync("content.wasm"))
const k=instance.exports
const ret=k.memory.grow(1)*65536
const memory=()=>Buffer.from(k.memory.buffer)
const data=ret+128
function span(offset,ptr,n){
    memory().writeUInt32LE(ptr,ret+offset)
    memory().writeUInt32LE(n,ret+offset+4)
    return ret+offset
}
let pairs=0,blobs=0,histories=0,ordinary=0,registered=0
for(const line of readFileSync("vectors","utf8").split("\n")){
    const [op,...fields]=line.split(" ")
    if(op==="registered"){
        const [name,shape,hz,,...installed]=fields
        memory().write(name,data,"hex")
        installed.forEach((v,i)=>memory().writeBigUInt64LE(BigInt(v),data+128+8*i))
        const bind=()=>k.laser_gc_content_registered(span(32,data,name.length/2),span(40,data+128,8),
            span(48,data+192,4),span(56,data+224,32),ret)
        assert.equal(bind(),0)
        assert.equal(memory().readUInt32LE(ret),shape.length/2)
        assert.equal(memory().subarray(data+224,data+224+shape.length/2).toString("hex"),shape)
        const settings=[BigInt(hz),512n,BigInt(installed[0]),BigInt(installed[4])]
        settings.forEach((v,i)=>assert.equal(memory().readBigUInt64LE(data+192+8*i),v))
        memory()[data+160]^=1
        assert.equal(bind(),0)
        assert.equal(memory().readUInt32LE(ret),0)
        registered+=2
    }
    if(op==="ordinary"){
        const [first,changed,hex,...words]=fields
        const n=hex.length/2
        memory().write(first,data,"hex")
        memory().write(changed,data+4,"hex")
        assert.equal(k.laser_gc_content_setup_word(span(32,data,4),span(40,data+8,4),ret),0)
        assert.equal(memory()[ret],1)
        assert.equal(memory().subarray(data+8,data+12).toString("hex"),first)
        assert.equal(k.laser_gc_content_ordinary(span(32,data+8,4),span(40,data+4,4),
            span(48,data+16,n),span(56,data+128,words.length),ret),0)
        assert.equal(memory().readUInt32LE(ret),1)
        assert.equal(memory().subarray(data+16,data+16+n).toString("hex"),hex)
        assert.equal(words.length,48)
        words.forEach((v,i)=>assert.equal(memory().readBigUInt64LE(data+128+8*i),BigInt(v)))
        ordinary++
    }
    if(op==="loaded"){
        const current=Number(fields[0])
        memory().writeUInt32LE(1,data)
        memory().writeUInt32LE(current,data+4)
        assert.equal(k.laser_gc_content_argument_words(span(48,data,4),span(56,data+4,4),
            span(64,data+8,8),ret),0)
        assert.equal(memory()[ret],1)
        assert.equal(memory().readUInt32LE(data+8),1)
        assert.equal(memory().readUInt32LE(data+12),current)
        pairs++
    }
    if(op==="sealed"){
        const [kind,setup,current,fill,digest,size]=fields.map(BigInt)
        const dst=span(48,data,Number(size)+4)
        assert.equal(k.laser_gc_content_blob_history(kind,Number(setup),Number(current),Number(fill),dst,ret),0)
        assert.equal(memory().readUInt32LE(ret+24),0)
        assert.equal(memory().readBigUInt64LE(ret),kind)
        assert.equal(memory().readBigUInt64LE(ret+8),digest)
        assert.equal(memory().readUInt32LE(data),Number(size))
        assert.deepEqual(memory().subarray(data+4,data+Number(size)+4),Buffer.alloc(Number(size),Number(fill)))
        histories++
    }
    if(op==="maker"){
        const [n,fill,digest,width]=fields.map(BigInt)
        const dst=span(48,data,Number(width))
        assert.equal(k.laser_gc_content_blob_history(7n,Number(n),-1,Number(fill),dst,ret),0)
        assert.equal(memory().readUInt32LE(ret+24),0)
        assert.equal(memory().readBigUInt64LE(ret+8),digest)
        assert.equal(memory().readUInt32LE(ret+32),Number(width))
        assert.equal(memory().readUInt32LE(data),Number(n))
        assert.deepEqual(memory().subarray(data+4,data+Number(width)),Buffer.alloc(Number(n),Number(fill)))
        assert.equal(k.laser_gc_content_owned_digest(7n,dst,ret),0)
        assert.equal(memory().readBigUInt64LE(ret),digest)
        blobs++
    }
}
assert(pairs>=3 && blobs>=10 && histories>=8 && ordinary===4 && registered===2)
console.log(pairs+2*blobs+histories+2*ordinary+registered)
