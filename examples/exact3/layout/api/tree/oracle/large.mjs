import {readFileSync} from "node:fs"
import {strict as assert} from "node:assert"
const {instance} = await WebAssembly.instantiate(readFileSync("tree.wasm"))
const {memory,__heap_base,laser_la_tree_order_trace} = instance.exports
const base = __heap_base.value
memory.grow(520)
const args = new Uint32Array(memory.buffer,base,8)
for (const line of readFileSync("answers.txt","utf8").split("\n")) {
  if (!line.startsWith("order ")) continue
  const [,count,want] = line.split(" ")
  const n = Number(count)
  const size = 24+(n+1)*56
  new Uint8Array(memory.buffer,base+32,8*(size+6*n+64)).fill(0)
  args.set([base+32,size,base+32+size*8,6*n+64])
  assert.equal(laser_la_tree_order_trace(base,base+8,n,base+16),0)
  assert.equal(new BigUint64Array(memory.buffer,base+16,1)[0],BigInt(want))
}
