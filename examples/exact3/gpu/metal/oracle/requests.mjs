import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const p = api.__heap_base.value
if (api.memory.buffer.byteLength < p + 144) api.memory.grow(1)
const view = new DataView(api.memory.buffer)
const sentinel = 0xa5a5a5a5a5a5a5a5n
const invoke = [
  null,
  () => api.laser_gm_clock_request(p, p + 8),
  n => api.laser_gm_buffer_requests(p, n, p + 8),
  (a, b) => api.laser_gm_pass_requests(p, a, b, -1n, p + 8)
]
function setup(length) {
  view.setUint32(p, p + 16, true)
  view.setUint32(p + 4, length, true)
  new Uint8Array(api.memory.buffer, p + 8, 128).fill(0xa5)
}
let traces = 0
for (const line of readFileSync('oracle/requests.tsv', 'utf8').trim().split('\n')) {
  const [kind, a, b, ...expected] = line.split(' ').map(BigInt)
  setup(expected.length)
  assert.equal(invoke[kind](a, b), 0)
  assert.equal(view.getUint32(p + 8, true), expected.length)
  for (const [i, value] of expected.entries()) {
    assert.equal(view.getBigUint64(p + 16 + i * 8, true), value)
  }
  assert.equal(view.getBigUint64(p + 16 + expected.length * 8, true), sentinel)
  traces++
}
for (const [kind, n] of [[1, 3], [2, 10], [3, 14]]) {
  setup(n - 1)
  assert.equal(invoke[kind](2n, 3n), 4, 'short loan must fail its precondition')
  assert.ok(new Uint8Array(api.memory.buffer, p + 8, 128).every(b => b === 0xa5))
}
console.log(JSON.stringify({ traces, short_loans: 3 }))
