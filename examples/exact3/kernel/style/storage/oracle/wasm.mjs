// Exercise the joined Wasm ABI directly, including slice descriptors,
// 64-bit change sets and the tag, payload and bits of a returned row.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const bytes = Buffer.from(k.memory.buffer, base, 2048)
function slice(slot, data, length) {
  bytes.writeUInt32LE(base + data, slot)
  bytes.writeUInt32LE(length, slot + 4)
  return base + slot
}

const mask = slice(0, 64, 4)
const patch = slice(8, 96, 4)
const changed = slice(16, 128, 4)
const ids = slice(24, 160, 63)
const steps = slice(32, 224, 256)
const counts = {}
function call(name, ...args) {
  bytes.fill(0, 48, 64)
  assert.equal(k['laser_ks_' + name](...args, base + 48), 0, name)
  counts[name] = (counts[name] ?? 0) + 1
  return bytes.readUInt32LE(48)
}

function vectors(path) {
  return readFileSync(path, 'utf8').trimEnd().split('\n').map(line => {
    const [tag, data] = line.split(' ')
    return [tag, Buffer.from(data, 'hex')]
  })
}
const records = vectors('storage/oracle/vectors.txt')
const get = key => records.find(([tag]) => tag === key)[1]
const has = (raw, start, id) => (raw[start + (id >> 3)] & (1 << (id % 8))) !== 0
for (const [tag, row] of records) {
  if (tag !== 'project') continue
  row.copy(bytes, 64, 0, 64)
  const all = Array.from({ length: 256 }, (_, i) => i).filter(i => has(row, 64, i))
  assert.equal(call('inherited_style_new', ids), all.length)
  assert.deepEqual([...bytes.subarray(160, 160 + all.length)], all)
  const selected = all.filter(i => has(row, 0, i))
  assert.equal(call('inherited_style_copy_rows', mask, ids), selected.length)
  assert.deepEqual([...bytes.subarray(160, 160 + selected.length)], selected)
  for (const include of [true, false]) {
    let compact = 0n
    for (const [j, id] of all.entries()) {
      if (has(row, 96, id) && has(row, 0, id) === include) compact |= 1n << BigInt(j)
    }
    assert.equal(call('inherited_style_changed_mask', compact, changed), 1)
    const start = include ? 128 : 160
    assert.deepEqual(bytes.subarray(128, 160), row.subarray(start, start + 32))
  }
  const n = row.readUInt32LE(192)
  const selectedIds = Array.from({ length: n }, (_, i) => row.readUInt32LE(196 + 5 * i))
  const read = size => Array.from({ length: size }, (_, i) => bytes.readUInt32LE(224 + 4 * i))
  assert.equal(call('style_props_encode_overlaid', mask, patch, steps), n)
  assert.deepEqual(read(n), selectedIds.map((id, i) => id + 256 * row[200 + 5 * i]))
  assert.equal(call('style_props_encode_patch', mask, steps), n)
  assert.deepEqual(read(n), selectedIds.map(id => id + 256))
  const decode = [...selectedIds.filter(i => i < 36), 256, ...selectedIds.filter(i => i > 41)]
  assert.equal(call('style_props_decode_patch', mask, steps), decode.length)
  assert.deepEqual(read(decode.length), decode)
}

const fields = get('fields')
bytes.fill(0, 64, 96)
for (let id = 0; id < 256; id++) {
  assert.equal(call('style_props_get', id, 0, fields[id * 3]), fields[id * 3 + 1])
  assert.equal(bytes.readUInt32LE(52), id)
  assert.equal(call('style_props_set_dynamic', id, 1, mask, changed), fields[id * 3 + 2])
  const expected = Buffer.alloc(32)
  expected[id >> 3] = 1 << (id % 8)
  assert.deepEqual(bytes.subarray(128, 160), expected)
}
const numbers = get('numbers')
for (let i = 0; i < numbers.length; i += 13) {
  assert.equal(call('style_props_get', numbers[i], numbers.readUInt32LE(i + 1), 1), 29)
  assert.equal(bytes.readBigUInt64LE(56), numbers.readBigUInt64LE(i + 5))
}
const rules = get('rules')
bytes.fill(255, 64, 96)
let last = 0
for (let i = 0; i < rules.length; i += 2) {
  last = call('style_props_validate_domain', mask, last, 1)
  assert.equal(last, ((i + 2) << 16) | rules.readUInt16LE(i))
}
assert.equal(call('style_props_validate_domain', mask, last, 1), 1)
const alternate = new Map(readFileSync('storage/oracle/second.txt', 'utf8')
  .trimEnd().split('\n').map(line => line.split(' ').slice(1)))
for (const [tag, row] of vectors('oracle/vectors.txt')) {
  if (tag !== 'basis') continue
  const args = [4, 12, 16, 20, 24, 28].map(i => row.readUInt32LE(i))
  assert.equal(call('storage_basis', ...args, 0), row.readUInt32LE(32))
  const other = alternate.get(row.toString('hex'))
  assert.equal(call('storage_basis', ...args, 1), (other ? Buffer.from(other, 'hex') : row).readUInt32LE(32))
}
assert.equal(Object.keys(counts).length, 10)
console.log(JSON.stringify(counts))
