import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const { instance } = await WebAssembly.instantiate(readFileSync('app.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
const keys = [0, 1, 11, 0x7fffffff, 0x80000000, 0xffffffff]
for (const index of keys) {
  view.setUint32(ret, 0xffffffff, true)
  assert.equal(k.laser_gc_cue_roundtrip(index, ret), 0)
  assert.equal(view.getUint32(ret, true), 0)
}
console.log('Wasm matched', keys.length, 'nested cue edits')
