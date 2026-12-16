// Replay the tree digests on wasm32: every K test, then seeded parts and
// content keys against node's own SHA-256 (node:crypto) with Rust's
// framing of tree::digest and tree::content_key. Message sizes cross the
// 64-byte SHA-256 blocks and their padding edges. Exits nonzero on the
// first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const crypto = require('node:crypto')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
let api, base
function fresh() {
  api = new WebAssembly.Instance(mod).exports
  base = api.memory.grow(1) * 65536
}
fresh()

let seed = 0x0a3e_d16e_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

// Slices are {ptr, len} headers and scalars pass in place; the result goes
// to the last pointer.
// A call a precondition stops returns null: status 4, no result written.
function call(name, args, result = 'u64', stop = false) {
  let at = base + 16
  const plan = []
  for (const a of args) {
    if (a && a.kind) {
      const width = { u8: 1, u64: 8 }[a.kind]
      plan.push([a, at])
      at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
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
  if (stop) {
    assert.equal(code, 4, `${name} must stop`)
    assert.equal(out.readBigUInt64LE(base), 0x2121212121212121n, 'a stopped call writes no result')
    for (const [a, p] of plan) if (a.edit) assert.deepEqual([...out.subarray(p + 8, p + 8 + a.data.length)], a.data, 'a stopped call edits nothing')
    return null
  }
  assert.equal(code, 0, name)
  for (const [a, p] of plan) {
    if (!a.edit) continue
    if (a.kind === 'u8') a.data = [...out.subarray(p + 8, p + 8 + a.data.length)]
    else a.data = a.data.map((_, i) => out.readBigUInt64LE(p + 8 + i * 8))
  }
  return result === 'u32' ? out.readUInt32LE(base) : out.readBigUInt64LE(base)
}
const u8 = (data, edit = false) => ({ kind: 'u8', data, edit })
const u64 = (data, edit = false) => ({ kind: 'u64', data, edit })

// The model: Rust's framing over node's SHA-256.
function digest(parts) {
  const h = crypto.createHash('sha256')
  for (const p of parts) {
    const n = Buffer.alloc(8)
    n.writeBigUInt64LE(BigInt(p.length))
    h.update(n)
    h.update(Buffer.from(p))
  }
  return h.digest('hex')
}
function contentKey(identity, names, prints) {
  const h = crypto.createHash('sha256')
  h.update(Buffer.from(identity))
  names.forEach((n, i) => h.update(prints[i] === null ? Buffer.from(digest([Buffer.from('absent'), n])) : Buffer.from(prints[i])))
  return h.digest('hex')
}
const hexOf = data => Buffer.from(data).toString('latin1')

assert.equal(call('lo_digest_selftest', [], 'u32'), 0)
for (const name of ['known', 'refusals']) {
  assert.equal(api['laser_test_lo_digest_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}
assert.equal(api.laser_test_lo_content_key(base), 0)
assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1)

// Part lengths near the block edges: a message of 55 bytes pads into one
// block, 56 needs two.
const LENGTHS = [0, 1, 2, 7, 8, 9, 31, 32, 39, 40, 47, 48, 55, 56, 63, 64, 65, 111, 112, 127, 128, 200, 1000]
const piece = () => {
  const n = below(3) ? LENGTHS[below(LENGTHS.length)] : below(300)
  return Array.from({ length: n }, () => below(4) ? 97 + below(26) : below(256))
}
let calls = 0, refused = 0, stopped = 0, shortScratch = 0, keys = 0, absent = 0
for (let r = 0; r < rounds; ++r) {
  // tree::digest over parts drawn from one text, some sharing bytes.
  const text = []
  const parts = []
  const values = []
  for (let i = 0, n = below(7); i < n; ++i) {
    let at, p
    if (values.length && below(5) === 0) {
      const v = values[below(values.length)]
      at = parts[values.indexOf(v)] >> 32n
      p = v
    } else {
      p = piece()
      at = BigInt(text.length)
      text.push(...p)
    }
    parts.push(BigInt(at) << 32n | BigInt(p.length))
    values.push(p)
  }
  const size = values.reduce((s, p) => s + 8 + p.length, 0)
  let expected = BigInt(size), bad = -1
  if (parts.length && below(10) === 0) {
    bad = below(parts.length)
    parts[bad] = [span(text.length + 1, 0), span(below(text.length + 1), text.length + 1), MASK][below(3)]
    expected = TOP | BigInt(bad + 1)
    // An earlier bad part is reported first.
    for (let i = 0; i < bad; ++i) if (Number(parts[i] >> 32n) + Number(parts[i] & 0xffffffffn) > text.length) expected = TOP | BigInt(i + 1)
  }
  const room = below(5) === 0 && size ? below(size) : size + below(16)
  const scratch = u8(Array(room).fill(7), true)
  // A hex loan under 64 bytes stops the call before any edit.
  if (below(16) === 0) {
    assert.equal(call('lo_digest_abi', [u64(parts), u8(text), scratch, u8(Array(below(64)).fill(9), true)], 'u64', true), null)
    calls++
    stopped++
  }
  const hex = u8(Array(64 + below(3)).fill(9), true)
  assert.equal(call('lo_digest_abi', [u64(parts), u8(text), scratch, hex]), expected, `digest ${r}`)
  calls++
  if (bad >= 0) {
    assert(hex.data.every(v => v === 9))
    refused++
  } else if (room < size) {
    assert(hex.data.every(v => v === 9))
    shortScratch++
  } else {
    assert.equal(hexOf(hex.data.slice(0, 64)), digest(values), `digest ${r}`)
    assert(hex.data.slice(64).every(v => v === 9))
  }
  // tree::content_key over names with present and absent inputs.
  const ktext = []
  const put = p => { const at = ktext.length; ktext.push(...p); return span(at, p.length) }
  const identity = piece()
  const id = put(identity)
  const names = [], prints = [], nameWords = [], printWords = []
  for (let i = 0, n = below(6); i < n; ++i) {
    const name = Array.from({ length: below(3) ? below(12) : LENGTHS[below(LENGTHS.length)] }, () => 97 + below(26))
    names.push(name)
    nameWords.push(put(name))
    if (below(3) === 0) {
      prints.push(null)
      printWords.push(MASK)
      absent++
    } else {
      const f = [...Buffer.from(digest([name]))].slice(0, below(4) ? 64 : below(70))
      prints.push(f)
      printWords.push(put(f))
    }
  }
  let want = null
  const keySize = identity.length + prints.reduce((s, p) => s + (p === null ? 64 : p.length), 0)
  const absentRoom = names.reduce((m, n, i) => prints[i] === null ? Math.max(m, 22 + n.length) : m, 0)
  const need = keySize + absentRoom
  let lentNames = nameWords, lentPrints = printWords, idWord = id
  const fault = below(12)
  if (fault === 0 && nameWords.length) { lentPrints = printWords.slice(1); want = TOP }
  else if (fault === 1) { idWord = span(ktext.length, 1); want = TOP | 1n }
  else if (fault === 2 && nameWords.length) {
    const i = below(nameWords.length)
    lentNames = nameWords.slice(); lentNames[i] = span(ktext.length + 1, 0); want = TOP | BigInt(i + 2)
  } else if (fault === 3 && printWords.some(w => w !== MASK)) {
    const i = printWords.findIndex(w => w !== MASK)
    lentPrints = printWords.slice(); lentPrints[i] = span(0, ktext.length + 1); want = TOP | BigInt(nameWords.length + i + 2)
  }
  const kroom = below(5) === 0 && need ? below(need) : need + below(16)
  const kscratch = u8(Array(kroom).fill(7), true)
  if (below(16) === 0) {
    assert.equal(call('lo_content_key_abi', [idWord, u64(lentNames), u64(lentPrints), u8(ktext), kscratch, u8(Array(below(64)).fill(9), true)], 'u64', true), null)
    calls++
    stopped++
  }
  const khex = u8(Array(64).fill(9), true)
  const got = call('lo_content_key_abi', [idWord, u64(lentNames), u64(lentPrints), u8(ktext), kscratch, khex])
  calls++
  if (want !== null) {
    assert.equal(got, want, `key refused ${r}`)
    assert(khex.data.every(v => v === 9))
    refused++
  } else {
    assert.equal(got, BigInt(need), `key size ${r}`)
    if (kroom < need) {
      assert(khex.data.every(v => v === 9))
      shortScratch++
    } else {
      assert.equal(hexOf(khex.data), contentKey(identity, names, prints), `key ${r}`)
      keys++
    }
  }
}
// Messages at the 4 GiB limit, from overlapping spans of one 1 MiB text:
// a size up to 0xffffffff is asked for, one past it is refused.
const MIB = 1 << 20
const big = u8(Array(MIB).fill(97))
// n counts, each at most 1 MiB, that add to total.
function counts(total, n) {
  const each = Math.floor(total / n)
  return Array.from({ length: n }, (_, i) => each + (i < total - each * n ? 1 : 0))
}
let limits = 0
for (const target of [0xfffffffe, 0xffffffff, 0x100000000, 0x100000001]) {
  const n = Math.ceil(target / (8 + MIB))
  const parts = counts(target - 8 * n, n).map(c => span(0, c))
  const hex = u8(Array(64).fill(9), true)
  const got = call('lo_digest_abi', [u64(parts), big, u8([], true), hex])
  assert.equal(got, target > 0xffffffff ? TOP : BigInt(target), `digest limit ${target}`)
  assert(hex.data.every(v => v === 9))
  const m = Math.ceil(target / MIB)
  const [id, ...prints] = counts(target, m + 1).map(c => span(0, c))
  const names = prints.map(() => span(0, 1))
  const khex = u8(Array(64).fill(9), true)
  const key = call('lo_content_key_abi', [id, u64(names), u64(prints), big, u8([], true), khex])
  assert.equal(key, target > 0xffffffff ? TOP : BigInt(target), `key limit ${target}`)
  assert(khex.data.every(v => v === 9))
  calls += 2
  limits += 2
}
assert(refused > 0 && stopped > 0 && shortScratch > 0 && keys > 0 && absent > 0 && limits === 8)
console.log(calls, refused, stopped, shortScratch, keys, absent)
