import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'

const [suite, changed] = process.argv.slice(2)
const fn = { fallback: 'laser_gc_fallback_replay', cost: 'laser_gc_parentless_cost' }[suite]
const { instance } = await WebAssembly.instantiate(readFileSync(changed ?? suite + '.wasm'))
const k = instance.exports
const ret = k.__heap_base.value
const trace = readFileSync(suite + '.bin')
k.memory.grow(Math.ceil((trace.length + 32) / 65536))
const view = new DataView(k.memory.buffer)
new Uint8Array(k.memory.buffer, ret + 32, trace.length).set(trace)
view.setUint32(ret + 8, ret + 32, true)
view.setUint32(ret + 12, trace.length, true)
function replay() {
  assert.equal(k[fn](ret + 8, ret), 0)
  return view.getUint32(ret, true)
}
const code = replay()
if (changed) assert.notEqual(code, 0, 'mutation survived')
else {
  assert.equal(code, 0, 'first divergent trace offset + 1')
  // Refuse malformed tails. Verify exact row and lane identification
  // on a bad final scale, and detect a stale generation on the edge.
  view.setUint32(ret + 12, trace.length - 1, true)
  assert.equal(replay(), 1)
  view.setUint32(ret + 12, trace.length, true)
  if (suite === 'fallback') {
    const link = 589*216 + 12
    view.setUint32(ret + 32 + link, 1, true)
    assert.equal(replay(), link + 1)
    view.setUint32(ret + 32 + link, 0, true)
    view.setUint32(ret + 32 + trace.length - 4, 0, true)
    assert.equal(replay(), trace.length - 3)
  }
}
console.log(suite, 'replay result', code)
