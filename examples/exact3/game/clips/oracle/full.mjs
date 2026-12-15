import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance}=await WebAssembly.instantiate(readFileSync('library.wasm'))
const k=instance.exports
const data=readFileSync('full.bin')
const base=k.__heap_base.value
assert.ok(base>=1048576)
k.memory.grow(Math.ceil((data.length+32)/65536))
const buf=new DataView(k.memory.buffer)
buf.setUint32(base,base+16,true)
buf.setUint32(base+4,data.length-8,true)
new Uint8Array(k.memory.buffer,base+16,data.length-8).set(data.subarray(8))
assert.equal(k.laser_gcx_digest(base,base+8),0)
assert.equal(buf.getBigUint64(base+8,true),data.readBigUInt64LE())
