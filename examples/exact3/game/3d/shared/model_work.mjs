// Invalid event tags cannot be issued by a statically checked caller.
// Call the exported Wasm entry to check the precondition before any edit.
import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync('model_work.wasm'))
const p=k.__heap_base.value
k.memory.grow(1)
const row=new BigUint64Array(k.memory.buffer,p,2)
const ok=new Uint8Array(k.memory.buffer,p+16,1)
assert.equal(k.laser_g3_model_work_new(p),0)
assert.equal(k.laser_g3_model_work_note(p,0,13n,p+16),0)
assert.equal(k.laser_g3_model_work_note(p,1,7n,p+16),0)
assert.equal(ok[0],1)
for (const event of [2,0xffffffff]) {
  ok[0]=91
  assert.equal(k.laser_g3_model_work_note(p,event,3n,p+16),4)
  assert.deepEqual([...row],[13n,7n])
  assert.equal(ok[0],91)
}
