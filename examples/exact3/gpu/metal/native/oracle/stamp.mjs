import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const p = api.__heap_base.value
if (api.memory.buffer.byteLength < p + 112) api.memory.grow(1)
const view = new DataView(api.memory.buffer)
const bytes = new Uint8Array(api.memory.buffer, p + 8, 104)
function setup(n) {
  bytes.fill(0xa5)
  view.setUint32(p, p + 16, true)
  view.setUint32(p + 4, n, true)
}
let traces = 0
for (const line of readFileSync('oracle/stamp.tsv', 'utf8').trim().split('\n')) {
  const [start,end,...expected] = line.split(' ').slice(1).map(BigInt)
  setup(expected.length)
  assert.equal(api.laser_gm_compute_stamp(p,start,end,p + 8), 0)
  assert.equal(view.getUint32(p + 8, true), expected.length)
  for (const [i,word] of expected.entries()) {
    assert.equal(view.getBigUint64(p + 16 + 8 * i,true), word)
  }
  assert.ok(bytes.slice(8 + expected.length * 8).every(b => b === 0xa5))
  traces++
}
let short = 0
for (let n = 0; n < 10; n++) {
  setup(n)
  assert.equal(api.laser_gm_compute_stamp(p,62n,63n,p + 8), 4)
  assert.ok(bytes.every(b => b === 0xa5))
  short++
}
console.log(JSON.stringify({ traces, short }))
