import { strict as assert } from 'node:assert'
import { readFileSync } from 'node:fs'

const { instance } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const { memory, __heap_base, laser_la_accepted_read, laser_la_accepted_change } = instance.exports
const base = __heap_base.value
memory.grow(16)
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
  if (result === 4) {
    assert.equal(args[12], 4)
    assert(row.every(word => word === 0xdeadbeef))
  } else {
    assert.equal(args[12], result === null ? 0 : 1)
    if (result !== null) assert.deepEqual([...row], result)
  }
  calls++
}
args[9] = 0
read(0n, 4)
args[9] = 1
row.set(a)
change(22, 0n, 4)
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
read(0n, 4)
row.set(a)
args[1] = 81
change(20, 0n, 4)
args[1] = meta.length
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
function counterStatus(op, id, status) {
  args[12] = 0xffffffff
  assert.equal(instance.exports.laser_la_counter_change(base, base + 8,
    op, id, base + 40, base + 48), 0)
  assert.equal(args[12], status)
  counterCalls++
}
function count(op, id, prior) {
  counterStatus(op, id, 0)
  assert.equal(reply[0], prior === null ? 0n : 0x100000000n + BigInt(prior))
}
args[11] = 2
counterStatus(20, 0n, 4)
args[11] = 3
counterStatus(22, 0n, 4)
args[1] = 81
counterStatus(20, 0n, 1)
assert.equal(reply[0], 89n)
args[1] = meta.length
// A saturated directory is a hard limit. A larger pool cannot help.
meta[1] = 0xffffffffn
counterStatus(20, 0n, 4)
assert.equal(meta[1], 0xffffffffn)
meta[1] = 0n
reply.fill(0xdeadbeefn)
count(23, key, null)
assert.deepEqual([...reply], [0n, 0n, 0n])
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

// Replay the stock Rust sequence. Each table keeps its own directory,
// pool and iteration cursor. All payload values are outputs of K calls.
const controls = { calls, row_bytes: row.byteLength, counter_calls: counterCalls }
const stock = readFileSync(process.argv[3])
assert(stock.length > 0 && stock.length % 40 === 0)
const words = new Uint32Array(stock.buffer, stock.byteOffset, stock.length / 4)
const rootMeta = loan(0, BigUint64Array, 81 + 80 * 8)
const rootPool = loan(2, BigUint64Array, 80 * 512)
loan(4, Uint32Array, 80)
loan(6, Uint32Array, 80, 3)
const countMeta = loan(0, BigUint64Array, 81 + 80 * 8)
const countPool = loan(2, BigUint64Array, 80 * 512)
// The comparison of fragment references only exposes sorted leftovers.
// Check the exact set after each batch, independent of hash iteration order.
let expectedOwners = []
let ownerRows = 0
function ownerChange(index, add, limit, code) {
  args[12] = 0xffffffff
  assert.equal(instance.exports.laser_la_owners_change(base, base + 8,
    base + 16, index, +add, limit, base + 40, base + 48), 0)
  assert.equal(args[12], code)
}
function ownerNext(after) {
  args[12] = 0xdeadbeef
  assert.equal(instance.exports.laser_la_owners_next(base + 8, base + 16,
    after, base + 40, base + 48), 0)
  return args[12]
}
function initOwners() {
  const buckets = loan(0, BigUint64Array, 4 * 32)
  const index = loan(2, BigUint64Array, 3 * 33)
  const values = loan(4, BigUint64Array, 33)
  const limit = 0xffffffffn
  args[1] = args[3] = args[5] = 0
  ownerChange(0, true, limit, 1)
  assert.equal(reply[0], 4n)
  args[1] = buckets.length
  args[3] = index.length
  args[5] = values.length
  for (const [at, len] of [[11, 0], [1, buckets.length - 1], [3, index.length - 1], [5, values.length - 1]]) {
    const original = args[at]
    args[at] = len
    ownerChange(1, true, limit, 4)
    args[at] = original
  }
  // A partial final metadata row is invalid even when the other
  // two loans agree with its truncated quotient.
  args[1] = 4 * 31
  args[3] = 3 * 32 + 1
  args[5] = 32
  ownerChange(0, false, limit, 4)
  args[1] = buckets.length
  args[3] = index.length
  args[5] = values.length
  ownerChange(0, true, 0n, 4)
  reply.fill(0xdeadbeefn)
  assert.equal(ownerNext(0), 0)
  assert(reply.every(word => word === 0xdeadbeefn))
  // Model mismatched loans. A stale full bucket array must not
  // publish an owner or reuse the reserved token at index zero.
  buckets.fill(0x100000001n)
  ownerChange(0, true, limit, 4)
  assert.equal(values[0], 0n)
  buckets.fill(0n)
  ownerChange(0xffffffff, true, limit, 0)
  const live = index[4]
  index[4] = 0n
  ownerChange(0xffffffff, true, limit, 4)
  index[4] = live
  index[3] = 0n
  ownerChange(0xffffffff, true, limit, 4)
  index[3] = 0xffffffffn
  assert.equal(values[1], 1n)
  values[1] = limit
  ownerChange(0xffffffff, true, limit, 4)
  assert.equal(values[1], limit)
  args[11] = 1
  assert.equal(ownerNext(0), 0xffffffff)
  args[11] = 2
  args[5] = 1
  assert.equal(ownerNext(0), 0xffffffff)
  args[5] = values.length
  ownerChange(0xffffffff, false, limit, 0)
  assert.equal(reply[0], limit)
  assert.equal(values[1], 0n)
  buckets.fill(0n)
  index.fill(0n)
  values.fill(0n)
}
function ownerEvent(op, index, present, prior) {
  if (ownerRows++ === 0) initOwners()
  if (op !== 227) {
    assert(op === 220 || op === 223)
    ownerChange(index, op === 220, 0xffffffffn, 0)
    assert.equal(reply[0], present ? BigInt(prior) : 0n)
  } else if (present) {
    expectedOwners.push([index, prior])
  } else {
    const entries = []
    let after = 0
    for (;;) {
      const next = ownerNext(after)
      if (!next) break
      assert(next > after && next <= 32)
      entries.push([Number(reply[0]), Number(reply[1])])
      after = next
    }
    entries.sort((a, b) => a[0] - b[0])
    assert.deepEqual(entries, expectedOwners)
    expectedOwners = []
  }
}
let previous = 0
for (let i = 0; i < words.length; i += 10) {
  const [op, index, generation, space, solver, fragment, present, x, y, z] = words.subarray(i, i + 10)
  if (op >= 200) {
    ownerEvent(op, index, present, x)
    continue
  }
  const id = BigInt(index) | (BigInt(generation) << 32n)
  const expected = present ? [x, y, z] : null
  args[0] = (op >= 100 ? countMeta : rootMeta).byteOffset
  args[2] = (op >= 100 ? countPool : rootPool).byteOffset
  if (op !== previous) reply.fill(0n)
  if (op === 27 || op === 24) {
    read(id, expected, op === 27)
  } else if (op === 127) {
    assert.equal(instance.exports.laser_la_pages_nodes(base, base + 8, base + 40, base + 48), 0)
    const tagged = new BigUint64Array(memory.buffer, base + 48, 1)[0]
    assert.equal(tagged, present ? 0x100000000n + BigInt(x) : 0n)
  } else if (op >= 100) {
    count(op - 100, id, present ? x : null)
  } else {
    row.set([space, solver, fragment])
    change(op, id, 0)
    assert.equal(reply[0], BigInt(present), 'presence at row ' + i / 10)
    if (present) assert.deepEqual([...row], expected, 'displaced value at row ' + i / 10)
  }
  if ((op === 27 || op === 127) && present) {
    assert.equal(reply[1], BigInt(index))
    assert.equal(reply[2], BigInt(generation))
  }
  previous = op
}
if (process.argv[4] === '--private') {
  args[12] = 0xffffffff
  assert.equal(instance.exports.laser_la_private_checks(base + 48), 0)
  assert.equal(args[12], 0, 'private test index')
}
assert(ownerRows > 0 && expectedOwners.length === 0)
console.log(JSON.stringify({ ...controls, stock_rows: stock.length / 40, owner_rows: ownerRows }))
