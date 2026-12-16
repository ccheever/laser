// Replay the output table on wasm32: every K test, then seeded tables
// against an independent model of Rust process::Output, command_output,
// process::tail, str::trim (the Unicode White_Space property of the
// regular expression engine), Unit::missing_requirements and the hourly
// artifacts fold. Exits nonzero on the first difference.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const rounds = Number(process.argv[3] || 20000)
const MASK = 0xffffffffffffffffn
const NONE = 0xffffffff
const TOP = 0x8000000000000000n
const COMMAND = 0x4000000000000000n
let api, base
function fresh() {
  api = new WebAssembly.Instance(mod).exports
  base = api.memory.grow(1) * 65536
}
fresh()

let seed = 0x0a3e_0047_2026_1216n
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

// The model.
const strict = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true })
function text(b) {
  try { return strict.decode(Uint8Array.from(b)) } catch { return null }
}
const trim = s => s.replace(/^\p{White_Space}+/u, '').replace(/\p{White_Space}+$/u, '')
function tail(s, limit) {
  const cps = Array.from(s)
  return limit >= cps.length ? s : cps.slice(cps.length - limit).join('')
}
const size = s => Buffer.byteLength(s, 'utf8')
const piece = (w, i) => w.slice(6 * i, 6 * i + 6)
function check(w, logs, bytes) {
  if (w.length % 6) return 1n
  for (let r = 0; r < w.length / 6; ++r) {
    const [success, timed, code, log] = piece(w, r)
    if (success > 1n) return BigInt(6 * r + 1)
    if (timed > 1n) return BigInt(6 * r + 2)
    if (code > 0xffffffffn) return BigInt(6 * r + 3)
    if (log >= BigInt(logs.length)) return BigInt(6 * r + 4)
  }
  for (let i = 0; i < logs.length; ++i) {
    const start = Number(logs[i] >> 32n), count = Number(logs[i] & 0xffffffffn)
    if (start > bytes.length || count > bytes.length - start || text(bytes.slice(start, start + count)) === null)
      return BigInt(w.length + i + 1)
  }
  return 0n
}
// Rust's answer for a row of a checked table: null when it succeeded,
// else [byte start, text] of tail(log.trim(), limit).
function failure(w, logs, bytes, row, limit) {
  const [success, , , log] = piece(w, row)
  const start = Number(logs[Number(log)] >> 32n)
  const s = text(bytes.slice(start, start + Number(logs[Number(log)] & 0xffffffffn)))
  if (success === 1n) return null
  const lead = size(s) - size(s.replace(/^\p{White_Space}+/u, ''))
  const t = trim(s)
  const kept = tail(t, limit)
  return [start + lead + size(t) - size(kept), kept]
}
// lo_output_failure refuses a row whose own words or log lo_output_check
// refuses.
function rowRefused(w, i, logs, bytes) {
  const [success, timed, code, log] = piece(w, i)
  if (success > 1n || timed > 1n || code > 0xffffffffn || log >= BigInt(logs.length)) return true
  const start = Number(logs[Number(log)] >> 32n), count = Number(logs[Number(log)] & 0xffffffffn)
  return start > bytes.length || count > bytes.length - start || text(bytes.slice(start, start + count)) === null
}
function finish(timed, status) {
  if (timed) return [0n, 1n, BigInt(NONE)]
  return [status === 0 ? 1n : 0n, 0n, BigInt(status)]
}
// hourly artifacts execute and its documentation step.
function fold(w, total, part, timed) {
  const t = piece(w, total), p = piece(w, part)
  if (t[0] > 1n || t[1] > 1n || p[0] > 1n || p[1] > 1n) return 2
  if (t[2] > 0xffffffffn || p[2] > 0xffffffffn || t[3] > 0xffffffffn) return 2
  if (timed && (t[4] + p[4] > MASK || t[5] + p[5] > MASK)) return 2
  const r = t.slice()
  if (timed) { r[4] += p[4]; r[5] += p[5]; r[1] |= p[1] }
  r[0] &= p[0]
  if (p[0] === 0n) r[2] = p[2]
  w.splice(6 * total, 6, ...r)
  return Number(r[1])
}

assert.equal(call('lo_output_selftest', [], 'u32'), 0)
for (const name of ['finish', 'budget', 'words', 'trim', 'failure', 'missing', 'fold']) {
  assert.equal(api['laser_test_lo_output_' + name](base), 0, name)
  assert.equal(Buffer.from(api.memory.buffer).readUInt8(base) & 1, 1, name)
}

const PIECES = ['a', 'error: x', ' ', '\t', '\n', '\r\n', '\u000b', '\u000c', '\u0085', '\u00a0', '\u1680',
  '\u2000', '\u2005', '\u200a', '\u200b', '\u2028', '\u2029', '\u202f', '\u205f', '\u3000', '\ufeff',
  '\u001f', '\u180e', '\u00e9', '\u{1d11e}', 'ok', '',
  // The ends of each UTF-8 length.
  '\u007f', '\u0080', '\u07ff', '\u0800', '\ud7ff', '\ue000', '\uffff', '\u{10000}', '\u{10ffff}']
const word = () => Array.from({ length: below(6) }, () => PIECES[below(PIECES.length)]).join('')
// Malformed UTF-8: a cut scalar, a lone or out-of-range lead, a follower
// outside 0x80 to 0xbf, overlong forms, surrogates and past U+10FFFF.
const BAD = [[0xc3], [0xa9], [0x80], [0xbf], [0xe2, 0x80], [0xf4, 0x8f, 0xbf], [0xed, 0xa0, 0x80], [0xed, 0xbf, 0xbf],
  [0xf4, 0x90, 0x80, 0x80], [0xc0, 0xaf], [0xc1, 0xbf], [0xff], [0xf5, 0x80, 0x80, 0x80], [0xc2, 0x41], [0xc3, 0xc0],
  [0xc3, 0x7f], [0xe1, 0x80, 0x41], [0xe0, 0x9f, 0xbf], [0xf0, 0x8f, 0xbf, 0xbf]]
const TIMES = [0n, 1n, 5n, 60000n, MASK, MASK - 3n, 1n << 63n]
let calls = 0, refused = 0, stopped = 0, failed = 0, messages = 0, shortMessages = 0, stops = 0
for (let r = 0; r < rounds; ++r) {
  // A table: log spans over one byte store, rows that name them.
  const bytes = []
  const logs = []
  const nlogs = below(5)
  for (let i = 0; i < nlogs; ++i) {
    const s = Buffer.from(word(), 'utf8')
    const start = bytes.length
    bytes.push(...s)
    if (below(8) === 0) bytes.push(...BAD[below(BAD.length)])
    logs.push(span(start, bytes.length - start))
  }
  // Sometimes a span that reaches past the bytes or reuses another.
  if (nlogs && below(16) === 0) logs[below(nlogs)] = [span(bytes.length + 1, 0), span(below(bytes.length + 1), bytes.length + 1)][below(2)]
  const rows = below(4) === 0 ? 5 + below(3) : below(5)
  const w = []
  for (let i = 0; i < rows; ++i) {
    const timed = below(4) === 0
    const status = [0, 0, 1, 3, 101, NONE][below(6)]
    const [success, t, code] = below(3) ? finish(timed, status) : [BigInt(below(2)), BigInt(below(2)), BigInt(status)]
    w.push(success, t, code, BigInt(nlogs ? below(nlogs) : 0), TIMES[below(TIMES.length)], TIMES[below(TIMES.length)])
  }
  if (rows && below(12) === 0) {
    const k = below(4)
    w[6 * below(rows) + k] = [2n, 2n, 0x100000000n, [BigInt(nlogs + below(3)), 0xffffffffn, 0x100000000n][below(3)]][k]
  }
  if (below(30) === 0) w.push(0n)
  const expected = check(w, logs, bytes)
  assert.equal(call('lo_output_check_abi', [u64(w), u64(logs), u8(bytes)]), expected, `check ${r}`)
  calls++
  if (expected) refused++
  const limit = [0, 1, 2, 3, 2000][below(5)]
  if (expected === 0n) {
    for (let i = 0; i < rows; ++i) {
      const f = failure(w, logs, bytes, i, limit)
      const got = call('lo_output_failure_abi', [u64(w), u64(logs), u8(bytes), i, BigInt(limit)])
      calls++
      if (f === null) assert.equal(got, MASK, `passed ${r}`)
      else {
        failed++
        assert.equal(got, span(f[0], size(f[1])), `failure ${r} ${JSON.stringify(f)}`)
        assert.equal(text(bytes.slice(f[0], f[0] + size(f[1]))), f[1])
      }
    }
  } else if (rows && w.length % 6 === 0) {
    // In a refused table the failure query refuses only a row whose own
    // words or log are refused, and answers the others.
    const i = below(rows)
    const got = call('lo_output_failure_abi', [u64(w), u64(logs), u8(bytes), i, BigInt(limit)])
    calls++
    if (rowRefused(w, i, logs, bytes)) assert.equal(got, MASK - 1n, `row refused ${r}`)
    else {
      const f = failure(w, logs, bytes, i, limit)
      assert.equal(got, f === null ? MASK : span(f[0], size(f[1])), `answered ${r}`)
    }
  }
  // Each row reads back through lo_output_get; a row that ends past the
  // words stops it.
  if (rows && expected === 0n && below(4) === 0) {
    const row = below(rows)
    const copy = u64(Array(6).fill(7n), true)
    assert.equal(call('lo_output_get_abi', [u64(w), row, copy], 'u32'), 1)
    assert.deepEqual(copy.data, piece(w, row))
    const short = u64(w.slice(0, 6 * (rows - 1) + 1 + below(5)))
    assert.equal(call('lo_output_get_abi', [short, rows - 1, u64(Array(6).fill(7n), true)], 'u32', true), null)
    calls += 2
    stopped++
  }
  // A row outside the words stops the failure query, also when the words
  // reach past the row's first four.
  if (rows && w.length % 6 === 0 && below(4) === 0) {
    const row = rows - 1
    const short = w.slice(0, 6 * row + 4 + below(2))
    assert.equal(call('lo_output_failure_abi', [u64(short), u64(logs), u8(bytes), row, BigInt(limit)], 'u64', true), null)
    calls++
    stopped++
  }
  // Unit::missing_requirements over the rows with one command each.
  const commandText = []
  const commands = []
  const strings = []
  for (let i = 0; i < rows; ++i) {
    const s = word() || 'true'
    strings.push(s)
    commands.push(span(commandText.length, size(s)))
    commandText.push(...Buffer.from(s, 'utf8'))
  }
  let bad = null
  if (rows && below(20) === 0) {
    bad = below(rows)
    if (below(2)) commands[bad] = span(commandText.length, 1)
    else { commands[bad] = span(commandText.length, 1); commandText.push(0xff) }
  }
  const dropped = rows && below(25) === 0
  const lent = dropped ? commands.slice(1) : commands
  let want
  if (expected) want = TOP | expected
  else if (dropped) want = TOP
  else if (bad !== null) want = TOP | COMMAND | BigInt(bad + 1)
  else {
    const parts = []
    for (let i = 0; i < rows; ++i) {
      const f = failure(w, logs, bytes, i, limit)
      if (f !== null) parts.push(`${strings[i]}: ${f[1]}`)
    }
    want = parts.length ? 'missing requirements: ' + parts.join(', ') : ''
  }
  const need = typeof want === 'string' ? size(want) : 0
  const room = below(4) === 0 && need ? below(need) : need + below(8)
  const message = u8(Array(room).fill(9), true)
  const got = call('lo_output_missing_abi', [u64(lent), u8(commandText), u64(w), u64(logs), u8(bytes), BigInt(limit), message])
  calls++
  if (typeof want !== 'string') {
    assert.equal(got, want, `missing refused ${r}`)
    assert(message.data.every(v => v === 9))
  } else {
    assert.equal(got, BigInt(need), `missing ${r} ${JSON.stringify(want)}`)
    if (need && room >= need) {
      assert.equal(Buffer.from(message.data.slice(0, need)).toString('utf8'), want, `message ${r}`)
      assert(message.data.slice(need).every(v => v === 9))
      messages++
    } else {
      assert(message.data.every(v => v === 9))
      if (need) shortMessages++
    }
  }
  // The artifacts fold over two rows of the table, valid or not.
  if (rows && w.length % 6 === 0) {
    const total = below(rows), part = below(rows), timed = below(3) !== 0
    // A row outside the words stops the fold before any edit.
    if (below(8) === 0) {
      const outside = u64(w.slice(), true)
      const [a, b] = below(2) ? [total, rows + below(2)] : [rows + below(2), part]
      assert.equal(call('lo_output_fold_abi', [outside, a, b, timed ? 1 : 0], 'u32', true), null)
      assert.deepEqual(outside.data, w)
      // Words that end one short of the last row, named as either row.
      const cut = u64(w.slice(0, w.length - 1), true)
      const [c, d] = below(2) ? [rows - 1, below(rows)] : [below(rows), rows - 1]
      assert.equal(call('lo_output_fold_abi', [cut, c, d, timed ? 1 : 0], 'u32', true), null)
      assert.deepEqual(cut.data, w.slice(0, w.length - 1))
      calls += 2
      stopped += 2
    }
    const before = w.slice()
    const model = w.slice()
    const answer = fold(model, total, part, timed)
    const words = u64(w.slice(), true)
    assert.equal(call('lo_output_fold_abi', [words, total, part, timed ? 1 : 0], 'u32'), answer, `fold ${r}`)
    calls++
    assert.deepEqual(words.data, answer === 2 ? before : model, `fold words ${r}`)
    if (answer === 1) stops++
  }
  // A run's end and a budget stop.
  const timed = below(3) === 0
  const status = [0, 1, 2, 255, NONE][below(5)]
  const ended = u64(Array(6 + below(2)).fill(7n), true)
  assert.equal(call('lo_output_finish_abi', [timed ? 1 : 0, status, 5, 11n, 13n, ended], 'u32'), 1)
  assert.deepEqual(ended.data.slice(0, 6), [...finish(timed, status), 5n, 11n, 13n])
  const error = ['budget-exceeded', 'budget-exceeded: 3 s', 'budget-exceede', 'interrupted', '', ' budget-exceeded'][below(6)]
  const stop = u64(Array(6).fill(7n), true)
  const budget = error.startsWith('budget-exceeded')
  assert.equal(call('lo_output_stop_abi', [u8([...Buffer.from(error)]), 3, stop], 'u32'), budget ? 1 : 0)
  assert.deepEqual(stop.data, budget ? [0n, 1n, BigInt(NONE), 3n, 0n, 0n] : Array(6).fill(7n))
  // trim and tail on their own.
  const s = word()
  const t = trim(s)
  const lead = size(s) - size(s.replace(/^\p{White_Space}+/u, ''))
  assert.equal(call('lo_output_trim_abi', [u8([...Buffer.from(s)])]), t ? span(lead, size(t)) : span(size(s), 0), `trim ${r} ${JSON.stringify(s)}`)
  assert.equal(call('lo_output_tail_abi', [u8([...Buffer.from(s)]), BigInt(limit)], 'u32'), size(s) - size(tail(s, limit)), `tail ${r}`)
  calls += 5
}
assert(refused > 0 && stopped > 0 && failed > 0 && messages > 0 && shortMessages > 0 && stops > 0)
console.log(calls, refused, stopped, failed, messages, shortMessages, stops)
