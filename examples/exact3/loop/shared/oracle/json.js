// Replay shared/json_read.lsrk on wasm32 against serde_json itself: every
// K test, the size limits, then seeded documents for each record type
// read_json reads (json_ref.py copies them from the pinned tree). The
// documents are valid and nearly valid: fields in any order, absent,
// repeated, spelled with escapes or unknown with nested values; the array
// form; wrong types; integers at and past their ranges; floats; strings
// with escapes, surrogates and every kind of scalar Rust's Debug escapes;
// whitespace and line breaks; then byte edits. K must return the value
// serde_json returns, as a canonical text, or its error's Display.
// Storage is sometimes short: K must then name a short slice with a need
// above its length, and a retry with that much must give the same answer.
//
//   node json.js corpus N          the first N documents, as "TYPE HEX"
//   node json.js WASM ROUNDS [RUST] the replay; RUST is json_ref's answers
//                                   to the corpus, which K must match line
//                                   for line
//
// json-schemas.json holds the schema words json_ref.py derives from the
// Rust types, and json-answers.sha256 the SHA-256 of serde_json's answers
// to the first 3000 and 20000 documents: without RUST, K's answers must
// have that digest. The whole shared check rebuilds both from the pinned
// tree and holds them equal to these files.
//
// Prints: calls 0 stopped accepted refusals short_answers retries
// debug_messages rust_lines. Exits nonzero on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
const LONG = 0x4000000000000000n
const BAD = 0x2000000000000000n
const NONE = MASK

let seed = 0x150_1d_2026_1216_0aan
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const chance = p => below(1000) < p * 1000
const pick = xs => xs[below(xs.length)]

const crypto = require('node:crypto')
const path = require('node:path')
const corpus = process.argv[2] === 'corpus'
const S = JSON.parse(fs.readFileSync(path.join(__dirname, 'json-schemas.json'), 'utf8'))
const schema = S.schema.map(BigInt)
const names = Buffer.from(S.names, 'hex')
const ROOTS = Object.entries(S.roots)
const kindOf = t => Number(schema[t] & 0xffn)
const argOf = t => Number(schema[t] >> 8n & 0xffffffffn)
const nameOf = span => names.subarray(Number(span >> 32n), Number(span >> 32n) + Number(span & 0xffffffffn)).toString()

// ---- Documents ----

const WS = ['', '', '', '', ' ', '  ', '\n', '\t', '\r\n', ' \n  ']
const ws = () => pick(WS)
// A scalar as a JSON escape, a surrogate pair above the BMP.
function uescape(u) {
  const h = x => '\\u' + x.toString(16).padStart(4, '0').replace(/[a-f]/g, c => chance(0.5) ? c.toUpperCase() : c)
  if (u < 0x10000) return h(u)
  const v = u - 0x10000
  return h(0xd800 + (v >> 10)) + h(0xdc00 + (v & 0x3ff))
}
function scalar() {
  const r = below(10)
  if (r < 3) return below(0x80)
  if (r < 6) return 0x80 + below(0x800 - 0x80)
  if (r < 9) { let u; do u = 0x800 + below(0x10000 - 0x800); while (u >= 0xd800 && u < 0xe000); return u }
  return 0x10000 + below(0x110000 - 0x10000)
}
// The JSON for a string: each scalar raw or escaped, now and then a
// malformed piece.
function jstring(text) {
  let s = '"'
  for (const ch of text) {
    const u = ch.codePointAt(0)
    if (u < 0x20 || u === 0x22 || u === 0x5c) s += pick({ 0x22: ['\\"', uescape(0x22)], 0x5c: ['\\\\', uescape(0x5c)], 8: ['\\b'], 0xc: ['\\f'], 0xa: ['\\n'], 0xd: ['\\r'], 9: ['\\t'] }[u] || [uescape(u)])
    else if (chance(0.15)) s += uescape(u)
    else if (u === 0x2f && chance(0.3)) s += '\\/'
    else s += ch
  }
  if (chance(0.006)) s += pick(['\\ud800', '\\udc00x', '\\x', '\\u12', '\x01', '\\ud83dx', '\\ud83d\\u0041'])
  return s + '"'
}
const WORDS = ['', 'a', 'b', 'ab', 'pid', 'key', 'x y', 'é', 'é́', '​', '﻿', '­', '\u0085', ' ', '😀', '͸', '',
  '\u0000', '\u007f', 'tab\there', 'line\nbreak', 'q"uote', 'back\\slash', 'cargo test -p exact-loop', 'loop/src/lib.rs']
function text() {
  if (chance(0.6)) return pick(WORDS)
  return Array.from({ length: below(6) }, () => String.fromCodePoint(scalar())).join('')
}
const NUMBERS = ['0', '1', '7', '255', '256', '65535', '65536', '4294967295', '4294967296', '9223372036854775807', '9223372036854775808',
  '18446744073709551615', '18446744073709551616', '-1', '-128', '-129', '-2147483648', '-2147483649', '-9223372036854775808',
  '-9223372036854775809', '-0', '0.0', '1.5', '-1.5', '1e3', '1E+2', '2e-1', '1e308', '1e400', '-1e400', '5e-324', '0.1', '123456789012345678901234567890',
  '1.7976931348623157e308', '4.9e-324', '9007199254740993', '0.30000000000000004', '1e-7', '1e21', '1e16', '100000000000000000000', '-0.0']
const BADNUM = ['01', '-', '1.', '1e', '1e+', '.5', '+1', '1.e3', '-a', '0x10']
function number(t) {
  if (chance(0.02)) return pick(BADNUM)
  if (t === undefined || chance(0.25)) return pick(NUMBERS)
  const k = kindOf(t)
  if (k === 4) return pick([String(below(1000)), (below(2000000) / 1000 - 1000).toString(), below(10) + 'e' + (below(40) - 20)])
  const bits = k === 4 ? 64 : argOf(t)
  const max = (1n << BigInt(k === 3 ? bits - 1 : bits)) - 1n
  const v = BigInt(below(1000)) * max / 999n
  return (k === 3 && chance(0.5) ? '-' : '') + v.toString()
}
// Any value, for unknown fields and wrong types.
function junk(depth) {
  const r = below(depth > 0 ? 9 : 6)
  if (r === 0) return 'null'
  if (r === 1) return pick(['true', 'false'])
  if (r < 4) return number()
  if (r < 6) return jstring(text())
  const n = below(4)
  if (r < 8) return '[' + Array.from({ length: n }, () => ws() + junk(depth - 1) + ws()).join(',') + ']'
  return '{' + Array.from({ length: n }, () => ws() + jstring(text()) + ws() + ':' + ws() + junk(depth - 1) + ws()).join(',') + '}'
}
function deep() {
  const n = below(300)
  let s = ''
  for (let i = 0; i < n; ++i) s += pick(['[', '{"k":'])
  let e = junk(0)
  for (const c of [...s.matchAll(/\[|\{"k":/g)].reverse()) e += c[0] === '[' ? ']' : '}'
  return s + e
}
function key(name) {
  if (chance(0.1)) return '"' + [...name].map(c => chance(0.3) ? uescape(c.codePointAt(0)) : c).join('') + '"'
  return jstring(name)
}
function value(t, depth) {
  if (chance(0.015) || depth < 0) return junk(2)
  const k = kindOf(t)
  if (k === 1) return pick(['true', 'false'])
  if (k === 2 || k === 3 || k === 4) return number(t)
  if (k === 5) return jstring(text())
  if (k === 6) return chance(0.3) ? 'null' : value(Number(schema[t + 1]), depth)
  if (k === 7) return '[' + Array.from({ length: below(4) }, () => ws() + value(Number(schema[t + 1]), depth - 1) + ws()).join(',') + ']'
  if (k === 8) {
    const keys = ['a', 'b', 'ab', 'é', '', 'z']
    return '{' + Array.from({ length: below(5) }, () => ws() + key(pick(keys)) + ws() + ':' + ws() + value(Number(schema[t + 1]), depth - 1) + ws()).join(',') + '}'
  }
  if (k === 9) {
    let items = Array.from({ length: argOf(t) }, (_, i) => value(Number(schema[t + 1 + i]), depth - 1))
    if (chance(0.05)) items = items.slice(0, below(items.length + 1))
    if (chance(0.05)) items.push(junk(1))
    return '[' + items.map(x => ws() + x + ws()).join(',') + ']'
  }
  // A struct.
  const n = argOf(t)
  const fields = Array.from({ length: n }, (_, i) => ({ name: nameOf(schema[t + 2 + 4 * i]), type: Number(schema[t + 3 + 4 * i]), flags: Number(schema[t + 5 + 4 * i]) }))
  if (chance(0.12)) {
    let items = fields.map(f => value(f.type, depth - 1))
    if (chance(0.3)) items = items.slice(0, below(n + 1))
    if (chance(0.1)) items.push(junk(1))
    return '[' + items.map(x => ws() + x + ws()).join(',') + ']'
  }
  let members = []
  for (const f of fields) {
    if (f.flags && chance(0.3)) continue
    if (chance(0.02)) continue
    members.push([key(f.name), value(f.type, depth - 1)])
    if (chance(0.02)) members.push([key(f.name), value(f.type, depth - 1)])
  }
  for (let i = below(3) === 0 ? below(3) + 1 : 0; i > 0; --i) members.push([jstring(pick(['unknown', 'x', 'pid2', 'Pid', 'key ', ''])), chance(0.05) ? deep() : junk(3)])
  if (chance(0.7)) members.sort(() => below(3) - 1)
  return '{' + members.map(([k, v]) => ws() + k + ws() + ':' + ws() + v + ws()).join(',') + '}'
}
function mutate(b) {
  const edits = 1 + below(2)
  for (let e = 0; e < edits; ++e) {
    const at = below(b.length + 1)
    const r = below(4)
    if (r === 0) b = b.subarray(0, at)
    else if (r === 1) b = Buffer.concat([b.subarray(0, at), b.subarray(at + 1)])
    else if (r === 2) b = Buffer.concat([b.subarray(0, at), Buffer.from([pick([...Buffer.from('{}[],:"\\ \n0-9aenul.')].concat([0xff, 0xc3, 0x01]))]), b.subarray(at)])
    else if (at < b.length) { b = Buffer.from(b); b[at] = pick([...Buffer.from('{}[],:"\\ 0e1')]) }
  }
  return b
}
function document() {
  const [root, t] = ROOTS[below(ROOTS.length)]
  let b = Buffer.from(ws() + value(t, 4) + ws())
  if (chance(0.1)) b = mutate(b)
  if (chance(0.01)) b = Buffer.concat([b, Buffer.from(pick([' x', ',', '{}', ' ', '\n']))])
  return [root, t, b]
}

if (corpus) {
  const n = Number(process.argv[3])
  const out = []
  for (let r = 0; r < n; ++r) { const [root, , b] = document(); out.push(root + ' ' + b.toString('hex')) }
  fs.writeSync(1, out.join('\n') + '\n')
  process.exit(0)
}

// ---- The replay ----

const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const rust = process.argv[4] ? fs.readFileSync(process.argv[4], 'utf8').trim().split('\n') : []
const DIGESTS = Object.fromEntries(fs.readFileSync(path.join(__dirname, 'json-answers.sha256'), 'utf8').trim().split('\n').map(l => l.split(' ')))
assert(DIGESTS[rounds], `json-answers.sha256 records no digest for ${rounds} documents`)
const digest = crypto.createHash('sha256')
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
const u64 = (data, edit = false) => ({ kind: 'u64', data: BigUint64Array.from(data), edit })

for (const name of ['holder_forms', 'holder_errors', 'debug_text', 'short', 'skip_ends', 'recursion', 'schema_edges']) {
  assert.equal(api['laser_test_lo_json_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}

// The size preconditions, at and just below each limit. The headers claim
// the length; a call below a limit reads "1" as Holder and refuses it
// within the first cells, which lie in memory, and a call at a limit stops
// before writing any.
const ARGS = ['schema', 'names', 's', 'cells', 'text', 'work', 'message']
function limit(lens) {
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, base + 16384)
  schema.forEach((w, i) => b.writeBigUInt64LE(w, base + 1024 + i * 8))
  names.copy(b, base + 4096)
  b.write('1', base + 6144)
  const where = [base + 1024, base + 4096, base + 6144, base + 8192, base + 10240, base + 12288, base + 14336]
  lens.forEach((len, i) => {
    b.writeUInt32LE(where[i], base + 32 + 16 * i)
    b.writeUInt32LE(len, base + 36 + 16 * i)
  })
  const ptr = i => base + 32 + 16 * i
  const code = api.laser_lo_json_read_abi(ptr(0), ptr(1), S.roots.Holder, ptr(2), ptr(3), ptr(4), ptr(5), ptr(6), base)
  const o = Buffer.from(api.memory.buffer)
  const untouched = [3, 4, 5, 6].every(i => o.readBigUInt64LE(where[i]) === 0x2121212121212121n)
  return { code, result: o.readBigUInt64LE(base), untouched }
}
const REAL = [schema.length, names.length, 1, 4, 4, 64, 128]
let stopped = 0, calls = 0
for (const k of [2, 3, 4, 5, 6]) {
  const lens = REAL.slice()
  lens[k] = 0x40000000
  assert.deepEqual(limit(lens), { code: 4, result: 0x2121212121212121n, untouched: true }, `${ARGS[k]} stops at its limit`)
  stopped++
  calls++
  if (k === 2) continue
  lens[k] -= 1
  const under = limit(lens)
  calls++
  assert.equal(under.code, 0, `${ARGS[k]} runs below its limit`)
  assert.equal(under.result & TOP, TOP, `${ARGS[k]} below its limit refuses "1"`)
}

// ---- Cells to the canonical text ----

function render(cells, text, t, cell) {
  const k = kindOf(t)
  const span = c => [Number(c >> 32n), Number(c & 0xffffffffn)]
  const block = c => { const [at, n] = span(c); assert(at + n <= cells.length, 'a block lies in cells'); return cells.slice(at, at + n) }
  if (k === 1) { assert(cell <= 1n); return cell ? 'true' : 'false' }
  if (k === 2) return cell.toString()
  if (k === 3) return BigInt.asIntN(64, cell).toString()
  if (k === 4) return 'f' + cell.toString(16).padStart(16, '0')
  if (k === 5) return string(text, cell)
  if (k === 6) { if (cell === NONE) return 'null'; const b = block(cell); assert.equal(b.length, 1); return '?' + render(cells, text, Number(schema[t + 1]), b[0]) }
  if (k === 7) return '[' + block(cell).map(c => render(cells, text, Number(schema[t + 1]), c)).join(',') + ']'
  if (k === 8) {
    const b = block(cell)
    const parts = []
    for (let i = 0; i < b.length; i += 2) parts.push(string(text, b[i]) + ':' + render(cells, text, Number(schema[t + 1]), b[i + 1]))
    return '{' + parts.join(',') + '}'
  }
  if (k === 9) return '(' + block(cell).map((c, i) => render(cells, text, Number(schema[t + 1 + i]), c)).join(',') + ')'
  const b = block(cell)
  assert.equal(b.length, argOf(t))
  return '<' + b.map((c, i) => render(cells, text, Number(schema[t + 3 + 4 * i]), c)).join(',') + '>'
}
function string(text, cell) {
  const at = Number(cell >> 32n), n = Number(cell & 0xffffffffn)
  assert(at + n <= text.length, 'a string lies in text')
  return 's' + text.subarray(at, at + n).toString('hex')
}

const SCHEMA = u64(schema), NAMES = u8(names)
function read(t, b, caps) {
  const args = [SCHEMA, NAMES, { kind: 'u32', value: t }, u8(b), { kind: 'u64', data: new BigUint64Array(caps[0]).fill(7n), edit: true },
    u8(Buffer.alloc(caps[1], 9), true), { kind: 'u64', data: new BigUint64Array(caps[2]).fill(7n), edit: true }, u8(Buffer.alloc(caps[3], 9), true)]
  calls++
  const r = call('lo_json_read_abi', args)
  return { r, cells: args[4].data, text: args[5].data, message: args[7].data }
}
function answer(t, got) {
  const { r, cells, text, message } = got
  if (r & TOP) {
    assert.equal(r & (LONG | BAD), 0n, 'no short or bad answer here')
    return 'ERR ' + message.subarray(0, Number(r & 0xffffffffn)).toString('hex')
  }
  const used = Number(r & 0xffffffffn), tused = Number(r >> 32n)
  assert(used >= 1 && used <= cells.length && tused <= text.length)
  assert(cells.subarray(used).every(c => c === 7n), 'cells past the used ones are untouched')
  return 'OK ' + render(Array.from(cells.subarray(0, used)), text.subarray(0, tused), t, cells[0])
}

const docs = Array.from({ length: rounds }, () => document())
let accepted = 0, refused = 0, shorts = 0, retries = 0, debug = 0
for (let r = 0; r < rounds; ++r) {
  const [root, t, b] = docs[r]
  const n = b.length
  const ample = [16 + 40 * (n + 1), n + 8, 16 + 40 * (n + 1), 256 + 2 * n]
  const got = read(t, b, ample)
  const mine = answer(t, got)
  digest.update(mine + '\n')
  if (r < rust.length) assert.equal(mine, rust[r], `document ${r} ${root} ${JSON.stringify(b.toString('latin1'))}`)
  if (mine.startsWith('OK')) accepted++
  else {
    refused++
    if (Buffer.from(mine.slice(4), 'hex').toString().includes('\\u{')) debug++
  }
  if (below(4) !== 0) continue
  // Short storage: each answer names a slice and a need above its
  // length; growing that slice reaches the same answer.
  let caps = ample.map(c => below(c + 1))
  for (let tries = 0; ; ++tries) {
    assert(tries < 64, 'retries end')
    const g = read(t, b, caps)
    if ((g.r & (TOP | LONG)) !== (TOP | LONG)) {
      assert.equal(answer(t, g), mine, `document ${r} after retries`)
      break
    }
    shorts++
    const k = Number(g.r >> 32n & 0xffn), need = Number(g.r & 0xffffffffn)
    assert(k >= 1 && k <= 4, 'a short slice is named')
    assert(need > caps[k - 1], `need ${need} exceeds the ${['cells', 'text', 'work', 'message'][k - 1]} length ${caps[k - 1]}`)
    if (k === 4) assert.equal(need, (mine.length - 4) / 2, 'the message need is exact')
    caps[k - 1] = Math.max(need, 2 * caps[k - 1])
    retries++
  }
}
const hex = digest.digest('hex')
console.error('json answers sha256', rounds, hex)
assert.equal(hex, DIGESTS[rounds], 'the answers are serde_json\'s, by their digest')
console.log(calls, 0, stopped, accepted, refused, shorts, retries, debug, Math.min(rust.length, rounds))
