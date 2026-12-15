import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
k.memory.grow(1)
const view = new DataView(k.memory.buffer)
for (let i = 0; i < 11; i++) {
  const trace = readFileSync('batch' + i + '.bin')
  new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, trace.length, true)
  assert.equal(k.laser_gc_read_replay(ret + 8, ret), 0)
  assert.equal(view.getUint32(ret, true), 0, 'batch ' + i + ' first divergent operation')
}
const lines = readFileSync('clock.txt', 'utf8').trimEnd().split('\n')
for (const row of lines) {
  const [now, threshold, answer] = row.split(' ')
  assert.equal(k.laser_gc_read_before(BigInt(now), BigInt(threshold), ret), 0)
  assert.equal(view.getUint8(ret), Number(answer))
}
console.log('wasm32 matched 11 recorder batches and ' + lines.length + ' predicates')
