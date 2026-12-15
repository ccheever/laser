// Feed the original bytes, including malformed UTF-8, to both actual Wasm
// interfaces. IDs must keep matching across successful and failed inputs.
import { readFileSync } from 'node:fs'
import assert from 'node:assert/strict'

const load = async path => (await WebAssembly.instantiate(readFileSync(path), {})).instance.exports
const ref = await load(process.argv[2])
const port = await load(process.argv[3])
const corpus = readFileSync(process.argv[4])
let offset = 0
function document() {
  const size = corpus.readUInt32LE(offset)
  const start = offset + 4
  offset = start + size
  assert(offset <= corpus.length)
  return corpus.subarray(start, offset)
}
function run(w, op, bytes) {
  const ptr = w.m_in(bytes.length)
  new Uint8Array(w.memory.buffer, ptr, bytes.length).set(bytes)
  return w[op](17, bytes.length)
}
const stats = {m_transitions: 0, m_gp_register_dsl: 0}
while (offset < corpus.length) {
  for (const op of ['m_transitions', 'm_gp_register_dsl']) {
    const bytes = document()
    try {
      const expected = run(ref, op, bytes)
      const actual = run(port, op, bytes)
      assert.equal(actual, expected)
      stats[op]++
    } catch (error) {
      console.error(op, stats[op], bytes.toString('hex'))
      throw error
    }
  }
  ref.m_remove(17)
  port.m_remove(17)
}
console.log(JSON.stringify(stats))
