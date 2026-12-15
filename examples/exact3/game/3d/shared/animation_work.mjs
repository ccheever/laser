import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync('animation_work.wasm'))
const p=k.__heap_base.value
k.memory.grow(1)
const bytes=new Uint8Array(k.memory.buffer,p,89)
bytes.fill(0x53)
assert.equal(k.laser_g3_motion_clear(p,1,p+88),0)
assert.equal(bytes[88],1)
assert.ok(bytes.subarray(0,88).every(byte=>byte===0))
assert.equal(k.laser_g3_motion_retained(p,31,9,27,p+88),0)
assert.equal(k.laser_g3_motion_note(p,5,3n,0n,p+88),0)
bytes[88]=67
const saved=bytes.slice()
for(const event of [6,0xffffffff]) {
  assert.equal(k.laser_g3_motion_note(p,event,7n,8n,p+88),4)
  assert.deepEqual(bytes,saved)
}
