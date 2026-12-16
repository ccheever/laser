// Exercise the joined Wasm ABI directly, including slice descriptors,
// 64-bit change sets and the tag, payload and bits of a returned row.
import assert from 'node:assert/strict'
import { readFileSync } from 'node:fs'

const { instance: { exports: k } } = await WebAssembly.instantiate(readFileSync(process.argv[2]))
const base = Number(k.__heap_base.value)
k.memory.grow(1)
const bytes = Buffer.from(k.memory.buffer, base, 32768)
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
  bytes.fill(0, 48, name === 'storage_capture' ? 80 : 64)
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
  if (Number.isNaN(numbers.readDoubleLE(i + 5))) assert(Number.isNaN(bytes.readDoubleLE(56)))
  else assert.equal(bytes.readBigUInt64LE(56), numbers.readBigUInt64LE(i + 5))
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
// Keep each descriptor, record and backing slice disjoint. Exercise a
// full-width mask and a selection that does not retain the old entry.
bytes.fill(0)
const raw = slice(128, 512, 256)
const blocks = slice(136, 2560, 4)
const pool = slice(144, 2624, 256)
const flags = slice(152, 6720, 8)
const data = slice(160, 6784, 520)
const selection = slice(168, 10944, 4)
const saved = slice(176, 10976, 63)
const copy = slice(184, 12000, 63)
const old = slice(192, 13024, 1)
const source = slice(200, 13040, 1)
const destination = slice(208, 13056, 1)
bytes.writeBigUInt64LE(0x13f800000n, 512 + 64 * 8)
bytes.writeBigUInt64LE(0x8000000000000001n, 512 + 60 * 8)
bytes.writeBigUInt64LE(1n, 6720)
bytes.writeBigUInt64LE(2n, 6720 + 5 * 8)
bytes.fill(255, 10944, 10976)
assert.equal(call('storage_capture', raw, blocks, pool), 0)
bytes.copy(bytes, 224, 48, 80)
assert.equal(bytes.readUInt32LE(2560 + 3 * 12), 255)
assert.equal(bytes.readUInt32LE(2624 + 255 * 16 + 4), 111)
assert.equal(call('storage_project', base + 224, blocks, pool, flags, data), 256)
bytes.copy(bytes, 256, 48, 56)
assert.deepEqual(bytes.subarray(6720, 6784), bytes.subarray(6784, 6848))
assert.equal(bytes.readBigUInt64LE(6784 + 8 * (9 + 2 * 60)), 0x8000000000000001n)
assert.equal(call('storage_inherit', base + 256, data, selection, saved), 0)
assert.equal(bytes.readUInt32LE(52), 63)
bytes.copy(bytes, 264, 48, 56)
assert.equal(bytes.readBigUInt64LE(10976 + 2 * 16 + 8), 0x3ff0000000000000n)
bytes.copy(bytes, 12000, 10976, 10976 + 63 * 16)
bytes.writeBigUInt64LE(0n, 12000 + 2 * 16 + 8)
const spans = slice(336, 14400, 63)
const lhs = slice(344, 15200, 4)
const rhs = slice(352, 15232, 4)
for (let i = 0; i < 63; i++) {
  bytes.writeUInt32LE(i === 7 ? 2 : 0, 14400 + i * 12)
  bytes.writeUInt32LE(2, 14404 + i * 12)
  bytes.writeUInt32LE(1, 14408 + i * 12)
}
bytes.writeBigUInt64LE(1n, 15256)
assert.equal(call('storage_typed', base + 264, base + 264, saved, copy, spans, spans, lhs, rhs), 132)
bytes.writeUInt32LE(255, 13040)
bytes.writeUInt32LE(7, 13044)
bytes.writeUInt32LE(3, 13048)
bytes.writeUInt32LE(0xffc12345, 13052)
assert.equal(call('storage_relative', old, source, selection, destination), 0)
assert.equal(bytes.readUInt32LE(52), 1)
assert.deepEqual(bytes.subarray(13040, 13056), bytes.subarray(13056, 13072))
const liveMask = slice(304, 14000, 4)
const chosen = slice(312, 14032, 4)
bytes.fill(255, 14000, 14032)
for (const [tag, row] of records) {
  if (tag !== 'resolved' || !row[1] || !row[2]) continue
  for (const [offset, pos] of [[14064, 3], [14080, 12]]) {
    bytes.writeUInt32LE(row[pos], offset)
    bytes.writeUInt32LE(row[0], offset + 4)
    bytes.writeBigUInt64LE(row.readBigUInt64LE(pos + 1), offset + 8)
  }
  bytes.fill(0xab, 14032, 14064)
  const action = call('storage_resolve', row[0], liveMask, base + 14064, base + 14080, chosen)
  assert.equal(action, row[21] * 2)
  const expected = Buffer.alloc(32, row[21] ? 0 : 0xab)
  if (row[21]) expected[row[0] >> 3] = 1 << (row[0] & 7)
  assert.deepEqual(bytes.subarray(14032, 14064), expected)
}
const path = slice(320, 14200, 5)
bytes.fill(0, 14160, 14184)
assert.equal(call('storage_file', 0, base + 14160, path), 5)
assert.equal(bytes.readUInt32LE(14160), 1)
assert.equal(bytes.toString('utf8', 14200, 14205), 'build')
const rendered = slice(328, 14300, 5)
assert.equal(call('storage_render', 3, path, 0, 0, rendered), 5)
assert.equal(bytes.toString('utf8', 14300, 14305), 'build')
bytes.fill(0, 14160, 14184)
assert.equal(call('storage_stderr', rendered, base + 14160, 0, 0), 1)
const loan = base + 10976 + 7 * 16
assert.equal(call('storage_set_fields', bytes.readUInt32LE(10976 + 7 * 16 + 4),
  liveMask, loan, loan, lhs, rhs, chosen), 2)
assert.equal(Object.keys(counts).length, 20)
console.log(JSON.stringify(counts))
