// Replay the named timing controls on wasm32: every K test, then seeded
// maps against an independent model of load, store, find, hit, set, all,
// widens, selected and add. Exits nonzero on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const MASK = 0xffffffffffffffffn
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

let seed = 0x2545f4914f6cdd1dn
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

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

// A model map: sorted distinct paths over a small alphabet, one bool per unit.
function sample() {
  const text = Array.from({ length: 1 + below(30) }, () => [67, 97, 46, 47, 108][below(5)])
  const key = s => Buffer.from(text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn))).toString('latin1')
  const units = below(4) === 0 ? 60 + below(10) : below(6)
  const pieces = new Map()
  // Cargo.lock has its own widening rule, so it often has a row.
  if (below(2) === 0) {
    const at = text.length
    text.push(...Buffer.from('Cargo.lock'))
    pieces.set('Cargo.lock', span(at, 10))
  }
  for (let i = 0; i < 6; ++i) {
    const start = below(text.length + 1)
    const s = span(start, below(Math.min(5, text.length - start) + 1))
    if (!pieces.has(key(s))) pieces.set(key(s), s)
  }
  const names = [...pieces.keys()].sort((a, b) => Buffer.compare(Buffer.from(a, 'latin1'), Buffer.from(b, 'latin1')))
  const full = below(2) === 0
  const rows = names.slice(0, below(names.length + 1)).map(k => ({ path: pieces.get(k), hits: Array.from({ length: units }, () => full || below(2) === 1) }))
  return { text, units, rows, key }
}

function words(m) {
  const stride = Math.ceil(m.units / 64)
  const w = [BigInt(m.rows.length), BigInt(m.units), ...m.rows.map(r => r.path)]
  for (const r of m.rows) {
    for (let j = 0; j < stride; ++j) {
      let v = 0n
      for (let u = j * 64; u < Math.min(m.units, j * 64 + 64); ++u) if (r.hits[u]) v |= 1n << BigInt(u % 64)
      w.push(v)
    }
  }
  return w
}

// The first refused word, one-based, or zero, in the documented order.
function refusal(w, text) {
  if (w.length < 2) return 1n
  if (w[0] > 0xffffn || w[1] > 0xffffn) return 1n
  const nr = Number(w[0]), nu = Number(w[1]), stride = Math.ceil(nu / 64)
  if (2 + nr + nr * stride !== w.length) return 1n
  const fits = s => {
    const start = Number(s >> 32n), count = Number(s & 0xffffffffn)
    return start <= text.length && count <= text.length - start
  }
  const bytes = s => Buffer.from(text.slice(Number(s >> 32n), Number(s >> 32n) + Number(s & 0xffffffffn)))
  const bp = 2 + nr
  for (let i = 0; i < nr; ++i) {
    if (!fits(w[2 + i])) return BigInt(2 + i + 1)
    if (i > 0 && Buffer.compare(bytes(w[1 + i]), bytes(w[2 + i])) !== -1) return BigInt(2 + i + 1)
    if (nu % 64 !== 0 && (w[bp + i * stride + stride - 1] >> BigInt(nu % 64)) !== 0n) return BigInt(bp + i * stride + stride)
  }
  return 0n
}

let calls = 0, refused = 0, stops = 0
for (const name of ['roundtrip', 'queries', 'edit', 'add', 'refusals', 'empty', 'storage', 'wide', 'spans', 'values']) {
  assert.equal(call('test_lo_controls_' + name, [], 'u32') & 1, 1, name)
}
assert.equal(call('lo_controls_selftest', [], 'u32'), 0)
for (let r = 0; r < rounds; ++r) {
  const m = sample()
  const w = words(m)
  if (below(4) === 0) {
    const i = below(w.length)
    w[i] = [MASK, next(), span(below(40), below(40)), BigInt(below(4)), 0x100000000n | BigInt(below(3)), w[i] | 1n << BigInt(63 - below(4))][below(6)]
  }
  const expect = refusal(w, m.text)
  const sink = u64(Array(w.length).fill(0n), true)
  const got = call('lo_controls_roundtrip', [u64(w), u8(m.text), sink])
  calls++
  if (expect !== 0n) {
    refused++
    assert.equal(got, TOP | expect, `refusal ${r}`)
    assert(sink.data.every(v => v === 0n))
    continue
  }
  assert.equal(got, BigInt(w.length))
  assert.deepEqual(sink.data, w)
  const short = u64(Array(w.length - 1).fill(7n), true)
  assert.equal(call('lo_controls_roundtrip', [u64(w), u8(m.text), short]), BigInt(w.length))
  assert(short.data.every(v => v === 7n))
  // A valid patch may have changed the map, so read it back from the words.
  const nr = Number(w[0]), nu = Number(w[1]), stride = Math.ceil(nu / 64)
  m.units = nu
  m.rows = Array.from({ length: nr }, (_, i) => ({
    path: w[2 + i],
    hits: Array.from({ length: nu }, (_, u) => ((w[2 + nr + i * stride + Math.floor(u / 64)] >> BigInt(u % 64)) & 1n) === 1n),
  }))
  const probe = below(3) === 0 ? [...Buffer.from('Cargo.lock')] : Array.from({ length: below(4) }, () => [67, 97, 46, 47, 108][below(5)])
  const pk = Buffer.from(probe).toString('latin1')
  const found = m.rows.findIndex(x => m.key(x.path) === pk)
  const apply = (op, row, unit, value, key, dst = u64([])) => call('lo_controls_apply', [u64(w), u8(m.text), op, row, unit, value, u8(key), dst])
  assert.equal(apply(0, 0, 0, 0, probe), BigInt(found < 0 ? 0xffffffff : found))
  const allHit = i => m.rows[i].hits.every(x => x)
  const widens = found < 0 || (pk === 'Cargo.lock' && allHit(found))
  assert.equal(apply(4, 0, 0, 0, probe), widens ? 1n : 0n)
  const unit = below(nu + 2)
  const selected = found < 0 ? 0 : unit >= nu ? 3 : m.rows[found].hits[unit] ? 1 : 2
  assert.equal(apply(5, 0, unit, 0, probe), BigInt(selected))
  calls += 3
  // Reads and edits inside and outside their preconditions.
  const row = below(nr + 1), value = below(2)
  const expectStop = row >= nr
  for (const op of [1, 2, 3]) {
    const dst = u64(Array(w.length).fill(0n), true)
    let status
    try {
      status = apply(op, row, unit, value, [], dst)
    } catch (e) {
      if (!(e instanceof Stopped)) throw e
      status = 'stopped'
      stops++
    }
    calls++
    if (expectStop) {
      assert.equal(status, 'stopped', `op ${op} row ${row}`)
      continue
    }
    if (op === 1) assert.equal(status, unit >= nu ? 0xffffffffn : m.rows[row].hits[unit] ? 1n : 0n)
    if (op === 3) assert.equal(status, allHit(row) ? 1n : 0n)
    if (op === 2) {
      if (unit >= nu) {
        assert.equal(status, REFUSED)
        continue
      }
      assert.equal(status, BigInt(w.length))
      const model = w.slice()
      const at = 2 + nr + row * stride + Math.floor(unit / 64), bit = 1n << BigInt(unit % 64)
      model[at] = value ? model[at] | bit : model[at] & ~bit
      assert.deepEqual(dst.data, model)
    }
  }
  // Append one row after the last.
  const start = below(m.text.length + 2), count = below(4)
  const flags = Array.from({ length: below(3) === 0 ? nu + 1 : nu }, () => below(3))
  const after = { path: span(start, count), hits: flags.map(f => f !== 0) }
  const inText = start <= m.text.length && count <= m.text.length - start
  const ordered = inText && (nr === 0 || Buffer.compare(Buffer.from(m.key(m.rows[nr - 1].path), 'latin1'), Buffer.from(m.key(after.path), 'latin1')) === -1)
  const counted = nr === 0 || flags.length === nu
  const n = nr === 0 ? flags.length : nu
  const dst = u64(Array(2 + (nr + 1) * (1 + Math.ceil(n / 64))).fill(0n), true)
  const status = apply(6, start, count, 0, flags, dst)
  calls++
  if (!(inText && ordered && counted)) {
    assert.equal(status, REFUSED)
    continue
  }
  const grown = { units: n, rows: nr === 0 ? [after] : [...m.rows, after] }
  assert.equal(status, BigInt(dst.data.length))
  assert.deepEqual(dst.data, words(grown))
}
assert(refused > 0 && refused < rounds && stops > 0)
// Each count at its limit of 65535 loads, one past it is refused. 65535
// rows name the paths "", "a", "aa" and so on.
let limits = 0
for (const [nr, nu] of [[0xffff, 0], [0x10000, 0], [1, 0xffff], [1, 0x10000]]) {
  const stride = Math.ceil(nu / 64)
  const text = Array(Math.max(nr - 1, 1)).fill(97)
  const w = [BigInt(nr), BigInt(nu)]
  for (let i = 0; i < nr; ++i) w.push(span(0, nr === 1 ? 1 : i))
  for (let i = 0; i < nr * stride; ++i) w.push(i % stride === stride - 1 && nu % 64 !== 0 ? (1n << BigInt(nu % 64 - 1)) : MASK)
  const sink = u64(Array(w.length).fill(0n), true)
  const got = call('lo_controls_roundtrip', [u64(w), u8(text), sink])
  if (nr > 0xffff || nu > 0xffff) {
    assert.equal(got, TOP | 1n, `limit ${nr} ${nu}`)
  } else {
    assert.equal(got, BigInt(w.length), `limit ${nr} ${nu}`)
    assert.deepEqual(sink.data, w)
  }
  limits++
}
console.log(calls, refused, stops, limits)
