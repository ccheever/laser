import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const [path, count] = process.argv.slice(2)
const {instance} = await WebAssembly.instantiate(readFileSync(path))
const {memory, __heap_base, laser_la_graph_replay} = instance.exports
memory.grow(1)
const ptr = __heap_base.value
const output = new Uint8Array(memory.buffer, ptr, 1)
for (let i = 0; i < Number(count); i++) {
  output[0] = 0
  assert.equal(laser_la_graph_replay(i, ptr), 0, 'trap on batch ' + i)
  assert.equal(output[0], 1, 'wrong result on batch ' + i)
}
console.log('Wasm replay batches passed', count)
