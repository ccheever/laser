// Only the K import graph is portable. The host still needs Apple Metal.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const api = instance.exports
const p = api.__heap_base.value
if (api.memory.buffer.byteLength < p + 17) api.memory.grow(1)
const bytes = new DataView(api.memory.buffer)
const answer = p + 16
bytes.setUint8(answer, 2)
assert.equal(api.laser_test_gm_landed(answer), 0)
assert.equal(bytes.getUint8(answer), 1)

// A wasm32 slice is a pointer and u32 element count, passed by address.
const rows = readFileSync('passes/oracle/vectors', 'utf8').split('\n')
let checked = 0
for (const row of rows.filter(s => s.startsWith('gm_test_threads('))) {
  const [, x, y, z, cap, total, ok] = row.match(
    /^gm_test_threads\(x: (\d+), y: (\d+), z: (\d+), cap: (\d+), total: (\d+), ok: (true|false)\)$/
  )
  bytes.setUint32(p, p + 8, true)
  bytes.setUint32(p + 4, 1, true)
  bytes.setBigUint64(p + 8, ~BigInt(total), true)
  bytes.setUint8(answer, 2)
  const status = api.laser_gm_passes_threads(+x, +y, +z, BigInt(cap), p, answer)
  assert.equal(status, 0, row)
  assert.equal(bytes.getBigUint64(p + 8, true), BigInt(total), row)
  assert.equal(bytes.getUint8(answer), Number(ok === 'true'), row)
  checked++
}
assert.ok(checked > 0)

// Exercise the same joined exports with high bits set. A successful
// serializer ignores probe data, and every nonzero open status is a miss.
let opens = 0
let saves = 0
for (const status of [0, 1, 2, 0xffffffff]) {
  for (const handle of [0n, 1n, 0x100000007n, 0xffffffffffffffffn]) {
    const expected = status === 0 ? handle : 0n
    bytes.setBigUint64(p, ~expected, true)
    assert.equal(api.laser_gm_open_cached(status, handle, p), 0)
    assert.equal(bytes.getBigUint64(p, true), expected)
    opens++
  }
  for (const probe of [0, 1]) {
    for (const consumed of [0, 1]) {
      bytes.setUint32(p, 0xffffffff, true)
      assert.equal(api.laser_gm_serialized(status, probe, consumed, p), 0)
      assert.equal(bytes.getUint32(p, true), status === 0 ? 0 : (probe && consumed ? 1 : 2))
      saves++
    }
  }
}
console.log(JSON.stringify({
  joined: true, thread_products: checked, archive_opens: opens, archive_saves: saves,
}))
