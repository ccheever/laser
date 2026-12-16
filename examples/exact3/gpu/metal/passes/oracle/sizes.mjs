// Replay the two pinned stage traces through the joined wasm32 ABI.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_gm_passes_sizes: sizes } = instance.exports
const p = __heap_base.value
if (memory.buffer.byteLength < p + 280) memory.grow(1)
const view = new DataView(memory.buffer)
const stage = new BigUint64Array(memory.buffer, p + 16, 33)
view.setUint32(p, p + 16, true)
view.setUint32(p + 4, 32, true)
function step(action, slot = 0, bytes = 0n) {
  view.setUint8(p + 8, 255)
  assert.equal(sizes(p, action, slot, bytes, p + 8), 0)
  return view.getUint8(p + 8)
}
const vectors = readFileSync(new URL('vectors', import.meta.url), 'utf8')
const cases = vectors.split('\n').filter(line => line.startsWith('gm_test_sizes('))
assert.equal(cases.length, 64)
for (const [index, line] of cases.entries()) {
  if (index % 32 === 0) stage.fill(0n)
  const fields = Object.fromEntries([...line.matchAll(/(\w+): (true|false|\d+)/g)]
    .map(([, key, value]) => [key, /^\d+$/.test(value) ? BigInt(value) : value === 'true']))
  if (fields.pipeline) assert.equal(step(0), 0)
  if (fields.buffer) assert.equal(step(1, Number(fields.slot), fields.bytes), 0)
  assert.equal(fields.available ? step(2) : 0, Number(fields.issued))
  assert.equal(stage[31], BigInt(fields.valid))
  assert.deepEqual([stage[0], stage[15], stage[30]], [fields.a, fields.b, fields.c])
}
const before = stage.slice()
let refusals = 0
function refuse(length, action, slot) {
  view.setUint32(p + 4, length, true)
  assert.equal(sizes(p, action, slot, 42n, p + 8), 4)
  assert.deepEqual(stage, before)
  refusals++
}
for (let n = 0; n <= 33; n++) if (n !== 32) refuse(n, 1, 0)
for (const slot of [31, 0xffffffff]) refuse(32, 1, slot)
for (const action of [3, 0xffffffff]) refuse(32, action, 0)
console.log(JSON.stringify({ stageVisits: cases.length, refusals }))
