// Replay the unit catalog on wasm32: every K test, then seeded catalogs
// against an independent model of load, store, find, edit and query.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const ABSENT = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
const REFUSED = 0x4000000000000000n
let api, base
function fresh() {
  api = new WebAssembly.Instance(mod).exports
  base = api.memory.grow(1) * 65536
}
fresh()
// An export returns 0, or 4 when a precondition stopped the call before any write.
class Stopped extends Error {}

let seed = 0x9e3779b97f4a7c15n
function next() {
  seed ^= seed << 13n; seed &= ABSENT
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= ABSENT
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

// Lay out slice headers and their data after the result word.
function call(name, args, result = 'u64') {
  let at = base + 16
  const plan = []
  for (const a of args) {
    if (a && a.kind) {
      const bytes = a.kind === 'u8' ? a.data.length : a.data.length * 8
      plan.push([a, at])
      at += 8 + Math.ceil(bytes / 8) * 8 + 8
    }
  }
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const [a, p] of plan) {
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(a.data.length, p + 4)
    if (a.kind === 'u8') Buffer.from(a.data).copy(b, p + 8)
    else a.data.forEach((v, i) => b.writeBigUInt64LE(v, p + 8 + i * 8))
  }
  const values = args.map(a => (a && a.kind) ? plan.find(([x]) => x === a)[1] : a)
  const code = api['laser_' + name](...values, base)
  const out = Buffer.from(api.memory.buffer)
  if (code !== 0) {
    assert.equal(code, 4, name)
    assert.equal(out.readBigUInt64LE(base), 0x2121212121212121n, 'a stopped call writes no result')
    for (const [a, p] of plan) if (a.edit) a.data.forEach((v, i) => assert.equal(out.readBigUInt64LE(p + 8 + i * 8), v))
    throw new Stopped(name)
  }
  for (const [a, p] of plan) {
    if (a.kind === 'u64' && a.edit) a.data = a.data.map((_, i) => out.readBigUInt64LE(p + 8 + i * 8))
  }
  return result === 'u32' ? out.readUInt32LE(base) : out.readBigUInt64LE(base)
}
const u8 = data => ({ kind: 'u8', data })
const u64 = (data, edit = false) => ({ kind: 'u64', data, edit })

// A catalog in the model: lists of rows whose spans refer to text, labels and numbers.
function sample() {
  const text = Array.from({ length: 1 + below(24) }, () => 97 + below(3))
  const piece = (optional) => {
    if (optional && below(3) === 0) return ABSENT
    const start = below(text.length + 1)
    return span(start, below(Math.min(4, text.length - start) + 1))
  }
  const labels = Array.from({ length: below(8) }, () => piece(false))
  const numbers = Array.from({ length: below(12) }, () => next())
  const list = () => {
    const start = below(labels.length + 1)
    return span(start, below(labels.length - start + 1))
  }
  const units = Array.from({ length: below(7) }, () => {
    const u = Array(28).fill(0n)
    for (const i of [0, 2]) u[i] = piece(false)
    for (const i of [1, 3, 4, 5, 6, 7, 8]) u[i] = piece(true)
    u[9] = piece(true)
    u[10] = u[9] === ABSENT ? ABSENT : piece(false)
    u[11] = u[9] === ABSENT ? ABSENT : piece(true)
    for (const i of [12, 13, 14, 15]) u[i] = list()
    u[16] = numbers.length >= 5 && below(2) ? span(below(numbers.length - 4), 5) : ABSENT
    for (let i = 17; i < 24; ++i) u[i] = below(3) ? BigInt(below(50)) : next()
    u[24] = BigInt(below(128))
    u[25] = BigInt(below(128))
    u[26] = BigInt(below(3))
    u[27] = [0n, 1n, 0xffffffffn][below(3)]
    return u
  })
  const names = []
  for (let i = 0; i < 5; ++i) names.push(piece(false))
  const key = s => Buffer.from(text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn))).toString('latin1')
  const seen = new Map()
  for (const s of names) if (!seen.has(key(s))) seen.set(key(s), s)
  const sorted = [...seen.keys()].sort((a, b) => Buffer.compare(Buffer.from(a, 'latin1'), Buffer.from(b, 'latin1')))
  const packages = sorted.slice(0, below(sorted.length + 1)).map(k => [seen.get(k), piece(false), list(), BigInt(below(2))])
  const copies = Array.from({ length: below(4) }, () => [piece(false), piece(false), piece(true), piece(true), piece(true)])
  return { text, units, packages, copies, labels, numbers, key }
}

function words(c) {
  return [BigInt(c.units.length), BigInt(c.packages.length), BigInt(c.copies.length), BigInt(c.labels.length), BigInt(c.numbers.length),
    ...c.units.flat(), ...c.packages.flat(), ...c.copies.flat(), ...c.labels, ...c.numbers]
}

// The first refused word, one-based, or zero. Mirrors the documented validation order.
function refusal(w, n) {
  if (w.length < 5) return 1n
  if (w[0] > 0xffffn || w[1] > 0xffffn || w[2] > 0xffffn || w[3] > 0xfffffn || w[4] > 0xfffffn) return 1n
  const [nu, np, nc, nl, nn] = w.slice(0, 5).map(Number)
  if (5 + nu * 28 + np * 4 + nc * 5 + nl + nn !== w.length) return 1n
  const fits = (s, limit, optional) => {
    if (s === ABSENT) return optional
    const start = Number(s >> 32n), count = Number(s & 0xffffffffn)
    return start <= limit && count <= limit - start
  }
  const up = 5, pp = up + nu * 28, cp = pp + np * 4, lp = cp + nc * 5
  for (let i = 0; i < nl; ++i) if (!fits(w[lp + i], n, false)) return BigInt(lp + i + 1)
  for (let i = 0; i < nu; ++i) {
    const u = w.slice(up + i * 28, up + i * 28 + 28)
    const ok = fits(u[0], n, false) && fits(u[1], n, true) && fits(u[2], n, false) &&
      [3, 4, 5, 6, 7, 8, 9].every(j => fits(u[j], n, true)) &&
      (u[9] === ABSENT) === (u[10] === ABSENT) && fits(u[10], n, true) &&
      (u[9] !== ABSENT || u[11] === ABSENT) && fits(u[11], n, true) &&
      [12, 13, 14, 15].every(j => fits(u[j], nl, false)) && fits(u[16], nn, true) &&
      (u[16] === ABSENT || (u[16] & 0xffffffffn) === 5n) &&
      u[24] <= 127n && u[25] <= 127n && u[26] <= 2n && (u[27] <= 1n || u[27] === 0xffffffffn)
    if (!ok) return BigInt(up + i * 28 + 1)
  }
  const bytes = s => w.text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn))
  for (let i = 0; i < np; ++i) {
    const at = pp + i * 4
    if (!fits(w[at], n, false)) return BigInt(at + 1)
    if (!fits(w[at + 1], n, false)) return BigInt(at + 2)
    if (!fits(w[at + 2], nl, false)) return BigInt(at + 3)
    if (w[at + 3] > 1n) return BigInt(at + 4)
    if (i > 0 && Buffer.compare(Buffer.from(bytes(w[at - 4])), Buffer.from(bytes(w[at]))) !== -1) return BigInt(at + 1)
  }
  for (let i = 0; i < nc; ++i) {
    const at = cp + i * 5
    if (!fits(w[at], n, false)) return BigInt(at + 1)
    if (!fits(w[at + 1], n, false)) return BigInt(at + 2)
    for (let j = 2; j < 5; ++j) if (!fits(w[at + j], n, true)) return BigInt(at + j + 1)
  }
  return 0n
}

const stored = w => w.slice()

// Catalogs at each count limit load and store; one more row is refused
// even when the length matches. Rows are the smallest valid ones.
function limits() {
  const unit = [0n, ABSENT, 0n, ...Array(9).fill(ABSENT), 0n, 0n, 0n, 0n, ABSENT, ...Array(11).fill(0n)]
  const cases = [[0, 0xffff, 28, () => unit], [1, 0xffff, 4, i => [span(2 * i, 2), 0n, 0n, 0n]],
    [2, 0xffff, 5, () => [0n, 0n, ABSENT, ABSENT, ABSENT]], [3, 0xfffff, 1, () => [0n]], [4, 0xfffff, 1, () => [0n]]]
  let checked = 0
  for (const [slot, limit, width, row] of cases) {
    for (const count of [limit, limit + 1]) {
      const n = 5 + count * width
      const text = Buffer.alloc(slot === 1 ? 2 * count : 0)
      for (let i = 0; slot === 1 && i < count; ++i) text.writeUInt16BE(i, 2 * i)
      const tp = base + 16
      const wp = tp + 8 + Math.ceil(text.length / 8) * 8 + 8
      const dp = wp + 8 + n * 8 + 8
      const extra = dp + 8 + n * 8 - api.memory.buffer.byteLength
      if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
      let b = Buffer.from(api.memory.buffer)
      b.writeUInt32LE(tp + 8, tp); b.writeUInt32LE(text.length, tp + 4); text.copy(b, tp + 8)
      b.writeUInt32LE(wp + 8, wp); b.writeUInt32LE(n, wp + 4)
      b.writeUInt32LE(dp + 8, dp); b.writeUInt32LE(n, dp + 4)
      const w = new BigUint64Array(api.memory.buffer, wp + 8, n)
      w.fill(0n, 0, 5)
      w[slot] = BigInt(count)
      for (let i = 0; i < count; ++i) w.set(row(i), 5 + i * width)
      new BigUint64Array(api.memory.buffer, dp + 8, n).fill(7n)
      assert.equal(api.laser_lo_catalog_roundtrip(wp, tp, dp, base), 0)
      b = Buffer.from(api.memory.buffer)
      const status = b.readBigUInt64LE(base)
      const words = b.subarray(wp + 8, wp + 8 + n * 8), stored = b.subarray(dp + 8, dp + 8 + n * 8)
      if (count === limit) {
        assert.equal(status, BigInt(n), `limit ${slot}`)
        assert.equal(Buffer.compare(words, stored), 0, `stored ${slot}`)
      } else {
        assert.equal(status, TOP | 1n, `over ${slot}`)
        assert(new BigUint64Array(api.memory.buffer, dp + 8, n).every(v => v === 7n))
      }
      checked++
    }
    fresh()
  }
  return checked
}

let calls = 0, refused = 0, stops = 0
for (const name of ['roundtrip', 'short_loan', 'find', 'edit', 'query', 'refusals', 'empty', 'bounds', 'storage']) {
  assert.equal(call('test_lo_catalog_' + name, [], 'u32') & 1, 1, name)
}
assert.equal(call('lo_catalog_selftest', [], 'u32'), 0)
calls += limits()
for (let r = 0; r < rounds; ++r) {
  const c = sample()
  let w = words(c)
  if (below(4) === 0) {
    const i = below(w.length)
    w[i] = [ABSENT, next(), span(below(30), below(30)), BigInt(below(4)), 0x100000000n | BigInt(below(3))][below(5)]
  }
  w.text = c.text
  const expect = refusal(w, c.text.length)
  const sink = u64(Array(w.length).fill(0n), true)
  const got = call('lo_catalog_roundtrip', [u64(w), u8(c.text), sink])
  calls++
  if (expect !== 0n) {
    refused++
    assert.equal(got, TOP | expect, `refusal ${r}`)
    assert(sink.data.every(v => v === 0n))
    continue
  }
  assert.equal(got, BigInt(w.length))
  assert.deepEqual(sink.data, stored(w))
  const short = u64(Array(w.length - 1).fill(7n), true)
  assert.equal(call('lo_catalog_roundtrip', [u64(w), u8(c.text), short]), BigInt(w.length))
  assert(short.data.every(v => v === 7n))
  // A valid mutation changes rows, so read the model back from the words.
  const nu = c.units.length, np = c.packages.length
  c.units = c.units.map((_, i) => w.slice(5 + i * 28, 5 + i * 28 + 28))
  c.packages = c.packages.map((_, i) => w.slice(5 + nu * 28 + i * 4, 5 + nu * 28 + i * 4 + 4))
  // Find the first unit with an id equal to a probe; packages by name.
  const probe = Array.from({ length: below(3) }, () => 97 + below(3))
  const pk = Buffer.from(probe).toString('latin1')
  const first = c.units.findIndex(u => c.key(u[0]) === pk)
  assert.equal(call('lo_catalog_apply', [u64(w), u8(c.text), 0, 0, 0, u8(probe), u64([])]), BigInt(first < 0 ? 0xffffffff : first))
  const pi = c.packages.findIndex(p => c.key(p[0]) === pk)
  assert.equal(call('lo_catalog_apply', [u64(w), u8(c.text), 1, 0, 0, u8(probe), u64([])]), BigInt(pi < 0 ? 0xffffffff : pi))
  // Edits within and outside their preconditions.
  const op = 2 + below(3), index = below(nu + 1)
  const value = [below(4), [0, 1, 2, 0xffffffff][below(4)], below(130)][op - 2]
  const allowed = index < nu && [value <= 2, value <= 1 || value === 0xffffffff, value <= 127][op - 2]
  const edited = u64(Array(w.length).fill(0n), true)
  let status
  try {
    status = call('lo_catalog_apply', [u64(w), u8(c.text), op, index, value, u8([]), edited])
  } catch (e) {
    if (!(e instanceof Stopped)) throw e
    status = 'stopped'
    stops++
  }
  if (!allowed) {
    assert.equal(status, 'stopped', `edit ${op} ${index} ${value}`)
  } else {
    assert.equal(status, BigInt(w.length))
    const model = stored(w)
    model[5 + index * 28 + [26, 27, 25][op - 2]] = BigInt(value)
    assert.deepEqual(edited.data, model)
  }
  assert.equal(call('lo_catalog_apply', [u64(w), u8(c.text), 5 + below(3), 0, 0, u8([]), u64([])]), REFUSED)
  calls += 4
  if (nu > 0) {
    const a = below(nu), b = below(nu)
    const u = c.units[a], v = c.units[b]
    const cmp = (x, y) => {
      if (x === ABSENT && y === ABSENT) return 1
      if (x === ABSENT) return 0
      if (y === ABSENT) return 2
      return Buffer.compare(Buffer.from(c.key(x), 'latin1'), Buffer.from(c.key(y), 'latin1')) + 1
    }
    let order = cmp(u[3], v[3])
    if (order === 1) order = cmp(u[2], v[2])
    let q = BigInt(order) | (u[27] === 0n ? 0n : 4n) | (u[26] === 2n ? 8n : 0n)
    const present = Number(u[24])
    if (present & 10) q |= ((present & 8) ? u[20] : u[18]) << 4n
    assert.equal(call('lo_catalog_query', [u64(w), u8(c.text), a, b]), q & ABSENT)
    calls++
  }
}
assert(refused > 0 && refused < rounds && stops > 0)
console.log(calls, refused, stops)
