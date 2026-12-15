import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_la_accepted_read, laser_la_accepted_change } = instance.exports
const base = __heap_base.value
memory.grow(1)
const args = new Uint32Array(memory.buffer, base, 16)
let top = base + 64
function loan(i, kind, n, width = 1) {
  args[i] = top
  args[i + 1] = n
  const values = new kind(memory.buffer, top, n * width)
  top += (values.byteLength + 7) & ~7
  return values
}
const meta = loan(0, BigUint64Array, 161)
const pool = loan(2, BigUint64Array, 1024)
const spare = loan(4, Uint32Array, 2)
const rows = loan(6, Uint32Array, 2, 3)
const row = loan(8, Uint32Array, 1, 3)
const reply = loan(10, BigUint64Array, 3)
const key = 0x8000000000000000n
const a = [17, 7, 47]
const b = [0xffffffff, 3, 0x80000000]
const zero = [0, 0, 0]
let calls = 0
function change(op, id, result) {
  args[12] = 0xffffffff
  assert.equal(laser_la_accepted_change(base, base + 8, base + 16, base + 24,
    op, id, base + 32, base + 40, base + 48), 0)
  assert.equal(args[12], result)
  calls++
}
function read(id, result, iterate = false) {
  args[12] = 0xffffffff
  row.fill(0xdeadbeef)
  assert.equal(laser_la_accepted_read(base, base + 8, base + 24, id,
    +iterate, base + 40, base + 32, base + 48), 0)
  assert.equal(args[12], result === null ? 0 : 1)
  if (result !== null) assert.deepEqual([...row], result)
  calls++
}
row.set(a)
// Each refused loan must leave the entire backing and input untouched.
for (const [at, result] of [[1, 1], [3, 2], [5, 3], [7, 4], [9, 4], [11, 4]]) {
  const size = args[at]
  args[at] = 0
  if (at === 5) args[7] = 0
  change(20, 0n, result)
  for (const data of [meta, pool, spare, rows]) assert(data.every(x => !x))
  assert.deepEqual([...row], a)
  args[at] = size
  args[7] = 2
}
change(20, 0n, 0)
assert.equal(reply[0], 0n)
// A truncated loan on an already published table must be refused
// before unpublishing anything, including a free-list entry.
args[5] = args[7] = 0
change(23, 0n, 4)
change(20, 0n, 4)
args[5] = args[7] = 2
read(0n, a)
read(key, null)
row.set(zero)
change(20, 0n, 0)
assert.equal(reply[0], 1n)
assert.deepEqual([...row], a)
read(0n, zero)
row.set(a)
change(20, 0n, 0)
assert.equal(reply[0], 1n)
assert.deepEqual([...row], zero)
row.set(b)
change(20, key, 0)
read(key, b)
read(0n, a)
change(23, 0n, 0)
assert.deepEqual([...row], a)
assert.deepEqual([...rows.subarray(0, 3)], zero)
change(20, 1n, 0)
assert.equal(reply[0], 0n)
reply.fill(0n)
read(0n, b, true)
assert.deepEqual([...reply.slice(1)], [0n, 0x80000000n])
read(0n, a, true)
assert.deepEqual([...reply.slice(1)], [1n, 0n])
read(0n, null, true)
change(26, 0n, 0)
assert.deepEqual([...row], a)
change(26, 0n, 0)
assert.deepEqual([...row], b)
assert.equal(reply[2] >> 32n, 1n)
assert(rows.every(x => !x))
read(key, null)

// Reuse the released buffers as an independent counter directory.
meta.fill(0n)
pool.fill(0n)
let counterCalls = 0
function count(op, id, prior) {
  args[12] = 0xffffffff
  assert.equal(instance.exports.laser_la_counter_change(base, base + 8,
    op, id, base + 40, base + 48), 0)
  assert.equal(args[12], 0)
  assert.equal(reply[0], prior === null ? 0n : 0x100000000n + BigInt(prior))
  counterCalls++
}
count(23, key, null)
count(20, key, null)
count(20, key, 1)
count(20, 0n, null)
count(23, key, 2)
count(23, key, 1)
count(23, key, null)
count(20, 0n, 1)
count(26, 0n, 2)
assert.equal(reply[2] >> 32n, 1n)
count(26, 0n, null)
console.log(JSON.stringify({ calls, row_bytes: row.byteLength, counter_calls: counterCalls }))
