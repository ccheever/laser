import {readFileSync} from 'node:fs'
import {strict as assert} from 'node:assert'
const {instance:{exports:k}}=await WebAssembly.instantiate(readFileSync(process.argv[2] ?? 'replay.wasm'))
const ret=k.__heap_base.value
k.memory.grow(2)
const mem=Buffer.from(k.memory.buffer)
for (const [name,stride] of [['data_vectors',17536],['roots',88],['packets',264]]) {
  const data=readFileSync((name==='data_vectors'?'data':name)+'.bin')
  for (let i=0;i<data.length;i+=stride) {
    mem.writeUInt32LE(ret+32,ret+8)
    mem.writeUInt32LE(stride,ret+12)
    data.copy(mem,ret+32,i,i+stride)
    assert.equal(k['laser_gc_pose_'+name](ret+8,ret),0)
    const result=mem.readUInt32LE(ret)
    if (result) {
      console.error(name,i/stride,result,data.subarray(i,i+stride).toString('hex'))
      throw Error("Rust mismatch")
    }
  }
  console.log(name,data.length/stride)
}
if (process.argv[3] === 'edges') {
  assert.equal(k.laser_test_gc_pose_edges(ret), 0)
  assert.equal(mem.readUInt32LE(ret), 0, 'private edge mismatch')
}
