import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('lists.wasm'))
const { memory, laser_la_lists_normalize, __heap_base } = instance.exports
const pos = __heap_base.value
memory.grow(1)
const args = new Uint32Array(memory.buffer, pos, 5)
args.set([pos + 32, 44, pos + 384, 37])
const row = new BigUint64Array(memory.buffer, pos + 32, 81)
const data = readFileSync('cases')
const cases = new BigUint64Array(data.buffer, data.byteOffset, data.length/8)
assert.equal(cases.length % 81, 0)
for (let i=0; i<cases.length; i+=81) {
  row.set(cases.subarray(i,i+44))
  row.fill(17n,44)
  assert.equal(laser_la_lists_normalize(pos,pos+8,pos+16),0)
  assert.equal(args[4],37)
  assert.deepEqual(row.subarray(44),cases.subarray(i+44,i+81))
}
console.log(cases.length/81)
