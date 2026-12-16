// Replay shared/json_write.lsrk on wasm32 against serde_json itself: every
// K test, the size limits, then the documents json.js generates. For each
// one serde_json reads, K reads it (json_read.lsrk) and writes what it
// read twice: as serde_json::to_vec writes the value, and as it writes
// serde_json::to_value of it (sorted keys). Both must be serde_json's
// bytes. Each document goes through the round trip ABI, so a document
// serde_json refuses must be refused by the read. Storage is sometimes
// short: K must then name a short slice with a need above its length,
// exact for dst, and a retry with that much must give the same answer.
//
//   node write.js WASM ROUNDS [RUST]   RUST is `json_ref write`'s
//                                      answers to json.js's corpus
//
// json-write-schemas.json holds json_ref.py's schemas with the
// serializer's flags, and json-write-answers.sha256 the SHA-256 of
// serde_json's answers to the first 3000 and 20000 documents: without
// RUST, K's answers must have that digest.
//
// Prints: calls 0 stopped written refused shorts retries rust_lines.
// Exits nonzero on the first difference.
const fs = require('node:fs')
const path = require('node:path')
const crypto = require('node:crypto')
const assert = require('node:assert/strict')
const { execFileSync } = require('node:child_process')
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
const LONG = 0x4000000000000000n

let seed = 0x3417e_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))

const S = JSON.parse(fs.readFileSync(path.join(__dirname, 'json-write-schemas.json'), 'utf8'))
const schema = BigUint64Array.from(S.schema.map(BigInt))
const names = Buffer.from(S.names, 'hex')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const rust = process.argv[4] ? fs.readFileSync(process.argv[4], 'utf8').trim().split('\n') : []
const DIGESTS = Object.fromEntries(fs.readFileSync(path.join(__dirname, 'json-write-answers.sha256'), 'utf8').trim().split('\n').map(l => l.split(' ')))
assert(DIGESTS[rounds], `json-write-answers.sha256 records no digest for ${rounds} documents`)
const docs = execFileSync('node', [path.join(__dirname, 'json.js'), 'corpus', String(rounds)], { maxBuffer: 1 << 30 }).toString().trim().split('\n')
  .map(l => { const [root, hex] = l.split(' '); return [root, S.roots[root], Buffer.from(hex || '', 'hex')] })
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(1) * 65536

// Slices are {ptr, len} headers and scalars pass in place; the result goes
// to the last pointer.
function call(name, args) {
  let at = base + 16
  const plan = []
  for (const a of args) {
    if (a.kind === 'u32') { plan.push([a, a.value, 0]); continue }
    const width = { u8: 1, u64: 8 }[a.kind]
    plan.push([a, at, width])
    at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
  }
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const [a, p, w] of plan) {
    if (!w) continue
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(a.data.length, p + 4)
    if (w === 1) Buffer.from(a.data).copy(b, p + 8)
    else new BigUint64Array(api.memory.buffer, p + 8, a.data.length).set(a.data)
  }
  const code = api['laser_' + name](...plan.map(([, p]) => p), base)
  assert.equal(code, 0, name)
  const out = Buffer.from(api.memory.buffer)
  for (const [a, p, w] of plan) {
    if (!a.edit) continue
    if (w === 1) a.data = Buffer.from(out.subarray(p + 8, p + 8 + a.data.length))
    else a.data = new BigUint64Array(api.memory.buffer.slice(p + 8, p + 8 + 8 * a.data.length))
  }
  return out.readBigUInt64LE(base)
}
const u8 = (data, edit = false) => ({ kind: 'u8', data: Buffer.from(data), edit })
const u64 = (n, fill) => ({ kind: 'u64', data: new BigUint64Array(n).fill(fill), edit: true })
const SCHEMA = { kind: 'u64', data: schema }, NAMES = u8(names)

for (const name of ['write_receipt', 'write_sorted', 'write_refusals']) {
  assert.equal(api['laser_test_lo_json_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}

// The size preconditions of lo_json_write, at and just below each limit.
// The headers claim the length; below a limit the call writes a Holder of
// two cells, which lie in memory, and at a limit it stops first.
function limit(lens) {
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, base + 16384)
  schema.forEach((w, i) => b.writeBigUInt64LE(w, base + 1024 + i * 8))
  names.copy(b, base + 4096)
  b.writeBigUInt64LE((1n << 32n) | 2n, base + 6144)
  b.writeBigUInt64LE(7n, base + 6152)
  b.writeBigUInt64LE(9n, base + 6160)
  const where = [base + 1024, base + 4096, base + 6144, base + 7168, base + 8192, base + 12288]
  lens.forEach((len, i) => {
    b.writeUInt32LE(where[i], base + 32 + 16 * i)
    b.writeUInt32LE(len, base + 36 + 16 * i)
  })
  const ptr = i => base + 32 + 16 * i
  const code = api.laser_lo_json_write_abi(ptr(0), ptr(1), S.roots.Holder, ptr(2), ptr(3), 0, ptr(4), ptr(5), base)
  const o = Buffer.from(api.memory.buffer)
  const untouched = o.readBigUInt64LE(where[4]) === 0x2121212121212121n && o.readBigUInt64LE(where[5]) === 0x2121212121212121n
  return { code, result: o.readBigUInt64LE(base), untouched, text: o.subarray(where[5], where[5] + 21).toString() }
}
const REAL = [schema.length, names.length, 3, 0, 64, 64]
let calls = 0, stopped = 0
for (const k of [2, 3, 4, 5]) {
  const lens = REAL.slice()
  lens[k] = 0x40000000
  assert.deepEqual(limit(lens), { code: 4, result: 0x2121212121212121n, untouched: true, text: '!'.repeat(21) }, `slice ${k} stops at its limit`)
  stopped++
  lens[k] -= 1
  const under = limit(lens)
  calls += 2
  assert.equal(under.code, 0, `slice ${k} runs below its limit`)
  assert.equal(under.result, 21n, `slice ${k} below its limit`)
  assert.equal(under.text, '{"pid":7,"expires":9}')
}

function round(t, b, sorted, caps) {
  const args = [SCHEMA, NAMES, { kind: 'u32', value: t }, u8(b), { kind: 'u32', value: sorted ? 1 : 0 }, u64(caps[0], 7n),
    u8(Buffer.alloc(caps[1], 9), true), u64(caps[2], 7n), u8(Buffer.alloc(caps[3], 9), true), u8(Buffer.alloc(caps[4], 9), true)]
  calls++
  const r = call('lo_json_round_abi', args)
  return { r, dst: args[9].data }
}

const digest = crypto.createHash('sha256')
let written = 0, refused = 0, shorts = 0, retries = 0
for (let r = 0; r < rounds; ++r) {
  const [root, t, b] = docs[r]
  const n = b.length
  const ample = [16 + 40 * (n + 1), 2 * n + 8, 16 + 40 * (n + 1), 256 + 2 * n, 64 + 8 * n]
  const parts = []
  for (const sorted of [false, true]) {
    const g = round(t, b, sorted, ample)
    if (g.r & TOP) {
      assert.equal(g.r & LONG, 0n, `document ${r} has room`)
      parts.push(null)
      continue
    }
    parts.push(g.dst.subarray(0, Number(g.r)).toString('hex'))
    if (below(4) !== 0) continue
    // Short storage, then retries until the same bytes come.
    let caps = ample.map(c => below(c + 1))
    for (let tries = 0; ; ++tries) {
      assert(tries < 64, 'retries end')
      const h = round(t, b, sorted, caps)
      if ((h.r & (TOP | LONG)) !== (TOP | LONG)) {
        assert.equal(h.r & TOP, 0n, `document ${r} written after retries`)
        assert.equal(h.dst.subarray(0, Number(h.r)).toString('hex'), parts.at(-1), `document ${r} after retries`)
        break
      }
      shorts++
      const k = Number(h.r >> 32n & 0xffn), need = Number(h.r & 0xffffffffn)
      assert(k >= 1 && k <= 4, 'a short slice is named')
      // A read that succeeds never writes its message, so 4 is dst.
      const slot = k === 4 ? 4 : k - 1
      if (slot === 4) assert.equal(need, parts.at(-1).length / 2, 'the dst need is exact')
      assert(need > caps[slot], `need ${need} exceeds the length ${caps[slot]} of slice ${slot}`)
      caps[slot] = Math.max(need, 2 * caps[slot])
      retries++
    }
  }
  assert.equal(parts[0] === null, parts[1] === null, `document ${r}: both reads agree`)
  const mine = parts[0] === null ? 'ERR' : `OK ${parts[0]} ${parts[1]}`
  if (parts[0] === null) refused++
  else written++
  digest.update(mine + '\n')
  if (r < rust.length) assert.equal(mine, rust[r], `document ${r} ${root} ${JSON.stringify(b.toString('latin1'))}`)
}
const hex = digest.digest('hex')
console.error('json write answers sha256', rounds, hex)
assert.equal(hex, DIGESTS[rounds], 'the answers are serde_json\'s, by their digest')
console.log(calls, 0, stopped, written, refused, shorts, retries, Math.min(rust.length, rounds))
