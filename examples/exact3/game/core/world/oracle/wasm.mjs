import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const { instance } = await WebAssembly.instantiate(readFileSync('driver.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
for (const [file, run] of [['staging.bin', k.laser_gc_world_replay],
                           ['loans.bin', k.laser_gc_scratch_replay]]) {
  const trace = readFileSync(file)
  k.memory.grow(Math.ceil((trace.length + 32) / 65536))
  const view = new DataView(k.memory.buffer)
  new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
  view.setUint32(ret + 8, ret + 32, true)
  view.setUint32(ret + 12, trace.length, true)
  assert.equal(run(ret + 8, ret), 0)
  assert.equal(view.getUint32(ret, true), 0, 'first divergent trace offset + 1')
  console.log('Wasm matched', file)
}
