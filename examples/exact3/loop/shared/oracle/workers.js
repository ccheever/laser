// Replay hourly::worker_settings on wasm32: every K test, then seeded
// variables and processor queries against a model of the Rust:
// deadlines::setting (usize::from_str, positive only, "{name} needs a
// positive integer", "{name}: {e}"), hourly::worker_count
// ("processor-count: {e}; ...") and the order of the closures, which ask
// the processor count only when every variable before it is absent.
// Exits nonzero on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const MASK = 0xffffffffffffffffn
const TOP = 0x8000000000000000n
const LONG = 0x4000000000000000n
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(1) * 65536

let seed = 0x3a7e_5eed_2026_1216n
function next() {
  seed ^= seed << 13n; seed &= MASK
  seed ^= seed >> 7n
  seed ^= seed << 17n; seed &= MASK
  return seed
}
const below = n => Number(next() % BigInt(n))
const span = (start, count) => BigInt(start) << 32n | BigInt(count)

// Slices are {ptr, len} headers and scalars pass in place; the result goes
// to the last pointer. A call a precondition stops returns null: status 4,
// no result written and no edit.
function call(name, args, stop = false) {
  let at = base + 16
  const plan = []
  for (const a of args) {
    if (a && a.kind) {
      const width = { u8: 1, u32: 4, u64: 8 }[a.kind]
      plan.push([a, at, width])
      at += 8 + Math.ceil(a.data.length * width / 8) * 8 + 8
    }
  }
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const [a, p, w] of plan) {
    b.writeUInt32LE(p + 8, p)
    b.writeUInt32LE(a.data.length, p + 4)
    a.data.forEach((v, i) => {
      if (w === 1) b.writeUInt8(v, p + 8 + i)
      else if (w === 4) b.writeUInt32LE(v, p + 8 + i * 4)
      else b.writeBigUInt64LE(v, p + 8 + i * 8)
    })
  }
  const values = args.map(a => (a && a.kind) ? plan.find(([x]) => x === a)[1] : a)
  const code = api['laser_' + name](...values, base)
  const out = Buffer.from(api.memory.buffer)
  const read = (a, p, w) => a.data.map((_, i) => w === 1 ? out.readUInt8(p + 8 + i) : w === 4 ? out.readUInt32LE(p + 8 + i * 4) : out.readBigUInt64LE(p + 8 + i * 8))
  if (stop) {
    assert.equal(code, 4, `${name} must stop`)
    assert.equal(out.readBigUInt64LE(base), 0x2121212121212121n, 'a stopped call writes no result')
    for (const [a, p, w] of plan) if (a.edit) assert.deepEqual(read(a, p, w), a.data, 'a stopped call edits nothing')
    return null
  }
  assert.equal(code, 0, name)
  for (const [a, p, w] of plan) if (a.edit) a.data = read(a, p, w)
  return out.readBigUInt64LE(base)
}
const arr = (kind, data, edit = false) => ({ kind, data, edit })

assert.equal(call('lo_workers_selftest', []) & 0xffffffffn, 0n)
for (const name of ['parse', 'order', 'refusals']) {
  assert.equal(api['laser_test_lo_workers_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}

// The model.
const NAMES = ['EXACT_HOURLY_WORKERS', 'EXACT_HOURLY_TEST_THREADS', 'RUST_TEST_THREADS']
const MAX = (1n << 64n) - 1n
function parse(bytes) {
  const s = Buffer.from(bytes).toString('latin1')
  if (!/^\+?[0-9]+$/.test(s)) return 0n
  const n = BigInt(s)
  return n > MAX ? 0n : n
}
// slots: [{kind, bytes}] for the three variables; query: {kind, count, bytes}
function model(slots, query) {
  const answer = []
  for (const chain of [[0], [1, 2]]) {
    const slot = chain.find(i => slots[i].kind !== 0)
    if (slot === undefined) {
      if (query.kind === 0) return { ask: true }
      if (query.kind === 2) return { message: [...Buffer.from('processor-count: '), ...query.bytes, ...Buffer.from('; allow host processor queries and retry scripts/hourly')] }
      answer.push(query.count)
    } else if (slots[slot].kind === 2) {
      return { message: [...Buffer.from(NAMES[slot] + ': '), ...slots[slot].bytes] }
    } else {
      const v = parse(slots[slot].bytes)
      if (v === 0n) return { message: [...Buffer.from(NAMES[slot] + ' needs a positive integer')] }
      answer.push(v)
    }
  }
  return { answer }
}

const VALUES = ['1', '2', '8', '+8', '007', '+007', '64', '0', '+0', '', '+', '-', '-1', ' 1', '1 ', '1e3', '0x10', '1_000', '18446744073709551615',
  '+18446744073709551615', '18446744073709551616', '99999999999999999999', '00000000000000000000018446744073709551615', '18446744073709551610', '1844674407370955161', '١']
const ERRORS = ['environment variable was not valid unicode: "\\xFF"', 'no rights', 'Operation not permitted (os error 1)', '', 'é']
const digits = () => {
  const r = below(4)
  if (r === 0) return VALUES[below(VALUES.length)]
  if (r === 1) return String(1 + below(512))
  if (r === 2) return (below(2) ? '+' : '') + '0'.repeat(below(3)) + String(next())
  return Array.from({ length: below(24) }, () => '0123456789+- x'[below(14)]).join('')
}
let calls = 0, refused = 0, stopped = 0, asks = 0, messages = 0, shorts = 0, answers = 0
for (let r = 0; r < rounds; ++r) {
  const text = []
  const put = s => { const b = [...Buffer.from(s)]; const at = text.length; text.push(...b); return [span(at, b.length), b] }
  const slots = [], kinds = [], values = []
  for (let i = 0; i < 3; ++i) {
    const kind = [0, 0, 1, 1, 1, 2][below(6)]
    if (kind === 0) { slots.push({ kind }); kinds.push(0); values.push(BigInt(below(2)) * next()) ; continue }
    const [w, b] = put(kind === 1 ? digits() : ERRORS[below(ERRORS.length)])
    slots.push({ kind, bytes: b }); kinds.push(kind); values.push(w)
  }
  // The processor query: not asked, a count, or an error.
  let query = { kind: [0, 1, 1, 2][below(4)] }
  if (query.kind === 1) query.count = BigInt(1 + below(4096))
  if (query.kind === 2) { const [w, b] = put(ERRORS[below(ERRORS.length)]); query.word = w; query.bytes = b }
  kinds.push(query.kind)
  values.push(query.kind === 1 ? query.count : query.kind === 2 ? query.word : next())
  let expected = model(slots, query)
  // Refused input now and then: a kind above 2, a span outside text, a zero count.
  let bad = below(16) === 0
  if (bad) {
    const f = below(3)
    if (f === 0) kinds[below(4)] = 3 + below(5)
    else if (f === 1) { const i = below(3); kinds[i] = 1 + below(2); values[i] = span(text.length + below(2), 1 - below(2) + 1) }
    else { kinds[3] = 1; values[3] = 0n }
    expected = { bad: true }
  }
  const room = below(4) === 0 ? below(100) : 120
  const message = arr('u8', Array(room).fill(9), true)
  const counts = arr('u64', [7n, 7n], true)
  if (below(32) === 0) {
    const k = arr('u32', kinds.slice(0, below(4))), v = arr('u64', values)
    call('lo_workers_abi', [k, v, arr('u8', text), counts, message], true)
    const k2 = arr('u32', kinds), v2 = arr('u64', values.slice(0, below(4)))
    call('lo_workers_abi', [k2, v2, arr('u8', text), counts, message], true)
    call('lo_workers_abi', [arr('u32', kinds), arr('u64', values), arr('u8', text), arr('u64', [7n].slice(0, below(2)), true), message], true)
    calls += 3; stopped += 3
  }
  const got = call('lo_workers_abi', [arr('u32', kinds), arr('u64', values), arr('u8', text), counts, message])
  calls++
  if (expected.bad) {
    assert.equal(got, 2n, `refused input ${r}`)
    refused++
  } else if (expected.ask) {
    assert.equal(got, 1n, `ask ${r}`)
    asks++
  } else if (expected.message) {
    const n = BigInt(expected.message.length)
    if (room < expected.message.length) {
      assert.equal(got, TOP | LONG | n, `short ${r}`)
      assert(message.data.every(x => x === 9))
      shorts++
    } else {
      assert.equal(got, TOP | n, `message ${r}`)
      assert.deepEqual(message.data.slice(0, expected.message.length), expected.message, `message ${r}`)
      assert(message.data.slice(expected.message.length).every(x => x === 9))
      messages++
    }
  } else {
    assert.equal(got, 0n, `answer ${r}`)
    assert.deepEqual(counts.data, expected.answer, `answer ${r}`)
    assert(message.data.every(x => x === 9))
    answers++
  }
  if (got !== 0n) assert.deepEqual(counts.data, [7n, 7n], 'only an answer writes counts')
  // usize::from_str alone.
  const s = digits()
  assert.equal(call('lo_workers_parse_abi', [arr('u8', [...Buffer.from(s)])]), parse([...Buffer.from(s)]), `parse ${JSON.stringify(s)}`)
  calls++
}
assert(refused > 0 && stopped > 0 && asks > 0 && messages > 0 && shorts > 0 && answers > 0)
console.log(calls, refused, stopped, asks, messages, shorts, answers)
