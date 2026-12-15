import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync('playing_slots.wasm'))
const p=k.__heap_base.value
k.memory.grow(1)
const v=new DataView(k.memory.buffer)
v.setUint32(p+16,p+48,true)
v.setUint32(p+20,1,true)
v.setBigUint64(p+48,76n,true)
v.setUint32(p,1,true)
assert.equal(k.laser_g3_playing_find(p,p+16,76,p+96),0)
assert.equal(v.getUint8(p+96),1)
v.setUint32(p,2,true)
v.setUint32(p+96,1234,true)
assert.equal(k.laser_g3_playing_find(p,p+16,76,p+96),4)
assert.equal(v.getUint32(p+96,true),1234)
assert.equal(k.laser_g3_animation_lower(p+16,1,0,0n,p+96),4)
assert.equal(v.getUint32(p+96,true),1234)
