import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance}=await WebAssembly.instantiate(readFileSync('graph.wasm'))
const k=instance.exports
const base=k.__heap_base.value
k.memory.grow(1)
const b=Buffer.from(k.memory.buffer)
const src=base+32,dst=base+48,first=base+64,second=base+96,row=base+128
function pair(i,key,value){b.writeUInt32LE(key,i);b.writeUInt32LE(value,i+4)}
pair(src,first,2)
pair(dst,second,2)
pair(first,1,5)
pair(first+16,1,6)
pair(row,1,7)
const change=i=>k.laser_gc_pages_copy_and_set(src,dst,i,row,base)
assert.equal(change(1),0)
assert.equal(b.readUInt32LE(base),1)
assert.equal(b.readUInt32LE(second+4),5)
assert.equal(b.readUInt32LE(second+20),7)
assert.equal(b.readUInt32LE(first+20),6)
assert.notEqual(change(2),0)
assert.equal(b.readUInt32LE(second+20),7)
pair(dst,second,1)
assert.equal(change(0),0)
assert.equal(b.readUInt32LE(base),5)
assert.equal(b.readUInt32LE(second+4),5)
console.log("shared cell copy, edit and refusals matched")
