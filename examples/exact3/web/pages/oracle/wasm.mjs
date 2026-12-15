import {readFileSync} from 'node:fs'
import assert from 'node:assert/strict'
const {instance:{exports:k}} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const p = Number(k.__heap_base.value)
k.memory.grow(1)
const results = new Uint8Array(k.memory.buffer)
let count = 0
for (const name of Object.keys(k).filter(n => n.startsWith('laser_test_web_pages_'))) {
  results[p] = 0
  assert.equal(k[name](p), 0, name)
  assert.equal(results[p], 1, name)
  count++
}
assert(count)
console.log(count)
