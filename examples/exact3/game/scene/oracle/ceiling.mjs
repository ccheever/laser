// Exercise the actual exported slice reader without embedding a 256 MiB
// literal in the Pilot suite. Fresh Wasm pages supply the zero shape bytes.
import { readFileSync } from 'node:fs'
import { strict as assert } from 'node:assert'
const {instance} = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const k = instance.exports
const base = k.__heap_base.value
const data = base + 64
const held = 1 << 28
k.memory.grow(Math.ceil((held + 65) / 65536))
const m = new DataView(k.memory.buffer)
const put = (i, n) => m.setUint32(i, n, true)
put(base, data)
put(data, 1)
put(data + 4, 60)
put(data + 8, 1)
let count = 0
for (const n of [held - 1, held, held + 1]) {
  put(base + 4, n)
  put(data + 20, n - 32)
  assert.equal(k.laser_gs_bundle(base, base + 8), 0)
  const result = Array.from({length: 7}, (_,i) => m.getUint32(base + 8 + 4 * i,true))
  const expected = n <= held ? [1,60,8,n - 8,n - 4,n,0] : [0,0,0,0,0,0,1]
  assert.deepEqual(result, expected, 'bundle content limit at ' + n)
  count++
}
// Restore the exact one-table fixture from tests/content_ceiling.rs.
// The original Rust construction verified that the tail is zero-filled.
const prefix = readFileSync('table-prefix.bin')
new Uint8Array(k.memory.buffer, data, prefix.length).set(prefix)
put(base + 4, held)
assert.equal(k.laser_gs_table_bytes(base, 0, base + 8), 0)
assert.equal(m.getUint32(base + 8, true), held - prefix.length + 4)
count++
console.log(count)
