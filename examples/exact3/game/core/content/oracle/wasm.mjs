import {readFileSync} from "node:fs"
import assert from "node:assert/strict"
const {instance}=await WebAssembly.instantiate(readFileSync("content.wasm"))
const k=instance.exports
const ret=k.__heap_base.value
k.memory.grow(2)
const mem=Buffer.from(k.memory.buffer)
const arg=ret+128
const bytes=arg+16
function input(hex) {
    const n=mem.write(hex,bytes,"hex")
    assert.equal(n*2,hex.length)
    mem.writeUInt32LE(bytes,arg)
    mem.writeUInt32LE(n,arg+4)
}
let calls=0
for(const line of readFileSync("vectors","utf8").split("\n")){
    const [op,...a]=line.split(" ")
    if(op==="hash"){
        input(a[1])
        assert.equal(k.laser_gc_content_hash(arg,ret),0)
        assert.equal(mem.readBigUInt64LE(ret),BigInt(a[0]))
    } else if(op==="part"){
        input(a[0])
        assert.equal(k.laser_gc_look_part_digest(arg,ret),0)
        assert.equal(mem.readBigUInt64LE(ret),BigInt(a[2]))
    } else if(op==="malformed"){
        input(a[0])
        assert.equal(k.laser_gc_look_part_decode(arg,ret),0)
        assert.equal(mem.readUInt32LE(ret+32),Number(a[1]))
        assert.equal(mem.readUInt32LE(ret+36),Number(a[2]))
    } else if(op==="asset"){
        input(a[3].slice(0,-16))
        assert.equal(k.laser_gc_authoring_description_digest(arg,ret),0)
        assert.equal(mem.readBigUInt64LE(ret),BigInt(a[1]))
    } else continue
    calls++
}
// Exercise the mutable descriptor ABI, including refusal without a write.
mem.writeUInt32LE(bytes,arg)
mem.writeUInt32LE(6,arg+4)
const descriptor=()=>Array.from({length:6},(_,i)=>mem.readBigUInt64LE(bytes+i*8))
assert.equal(k.laser_gc_registration_computed(arg,8n,2,11,5n,3n,ret),0)
assert.equal(mem[ret],1)
assert.deepEqual(descriptor(),[8n,2n,0n,11n,5n,3n])
assert.equal(k.laser_gc_registration_supplied(arg,9n,7,2,1n,ret),0)
assert.equal(mem[ret],1)
assert.deepEqual(descriptor(),[9n,7n,1n,2n,0n,1n])
mem.writeUInt32LE(5,arg+4)
assert.equal(k.laser_gc_registration_computed(arg,8n,2,11,5n,3n,ret),0)
assert.equal(mem[ret],0)
assert.deepEqual(descriptor(),[9n,7n,1n,2n,0n,1n])
console.log(calls+3)
