// A real over-limit source cannot live on the native test stack.
import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base=Number(k.__heap_base.value), length=16777217
k.memory.grow(258)
const dst=new Uint8Array(k.memory.buffer)
dst.fill(120,base+16,base+16+length)
new Uint32Array(k.memory.buffer,base+8,2).set([base+16,length])
assert.equal(k.laser_ks_grid_guards(base+8,base),0)
console.log(dst[base])
