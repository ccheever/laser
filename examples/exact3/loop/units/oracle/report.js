// Replay recorded stock reports through lo_units_report on wasm32. Each call
// starts with empty loans and grows the one K names until the report fits.
const fs = require('node:fs')
const assert = require('node:assert/strict')
const mod = new WebAssembly.Module(fs.readFileSync(process.argv[2]))
const api = new WebAssembly.Instance(mod).exports
const base = api.memory.grow(1) * 65536

function call(slices, scalars) {
  // Slices are [kind, data or length]; headers then bodies after the result word.
  let at = base + 16
  const plan = slices.map(([kind, data]) => {
    const length = typeof data === 'number' ? data : data.length
    const bytes = kind === 'u8' ? length : length * 8
    const p = at
    at += 8 + Math.ceil(bytes / 8) * 8 + 8
    return { kind, data, length, p }
  })
  const extra = at - api.memory.buffer.byteLength
  if (extra > 0) api.memory.grow(Math.ceil(extra / 65536))
  const b = Buffer.from(api.memory.buffer)
  b.fill(0x21, base, at)
  for (const s of plan) {
    b.writeUInt32LE(s.p + 8, s.p)
    b.writeUInt32LE(s.length, s.p + 4)
    if (typeof s.data !== 'number') {
      if (s.kind === 'u8') Buffer.from(s.data).copy(b, s.p + 8)
      else s.data.forEach((v, i) => b.writeBigUInt64LE(BigInt(v), s.p + 8 + i * 8))
    }
  }
  const [w, text, inputs, ...loans] = plan
  assert.equal(api.laser_lo_units_report(w.p, text.p, inputs.p, ...scalars, ...loans.map(s => s.p), base), 0)
  const out = Buffer.from(api.memory.buffer)
  const read = s => s.kind === 'u8'
    ? out.subarray(s.p + 8, s.p + 8 + s.length)
    : Array.from({ length: s.length }, (_, i) => out.readBigUInt64LE(s.p + 8 + i * 8))
  return { status: out.readBigUInt64LE(base), loans: loans.map(read) }
}

const kinds = ['u64', 'u8', 'u64', 'u64', 'u64', 'u64', 'u64', 'u64', 'u64', 'u8']
function report(words, text, inputs, margin, wanted) {
  const sizes = kinds.map(() => 0)
  for (let round = 0; round < 40; ++round) {
    const r = call([['u64', words], ['u8', text], ['u8', inputs], ...kinds.map((k, i) => [k, sizes[i]])],
      [BigInt(margin), wanted ? 1 : 0, 1])
    if (r.status === 0n) return { r: r.loans[7], p: r.loans[8], s: r.loans[9], rounds: round }
    assert.equal(r.status >> 56n, 0x80n, `report failed ${r.status.toString(16)}`)
    const loan = Number((r.status >> 48n) & 0xffn)
    const need = Number(r.status & 0xffffffffffffn)
    assert(loan >= 1 && loan <= 10 && need > sizes[loan - 1], `loan ${loan} need ${need}`)
    sizes[loan - 1] = need
  }
  assert.fail('loans did not converge')
}

// A refused catalog names its word before any loan is checked, and package
// input flags must match the packages one for one.
const REFUSED = 0x4000000000000000n, STEP = 0x4000010000000000n
function refusals(words, text, inputs, margin, wanted) {
  const empty = kinds.map(k => [k, 0])
  const huge = [0x10000n, ...words.slice(1)]
  assert.equal(call([['u64', huge], ['u8', text], ['u8', inputs], ...empty], [BigInt(margin), wanted ? 1 : 0, 1]).status, REFUSED | 1n)
  assert.equal(call([['u64', words], ['u8', text], ['u8', [...inputs, 0]], ...empty], [BigInt(margin), wanted ? 1 : 0, 1]).status, STEP)
  if (inputs.length > 0) {
    assert.equal(call([['u64', words], ['u8', text], ['u8', inputs.slice(1)], ...empty], [BigInt(margin), wanted ? 1 : 0, 1]).status, STEP)
  }
}

let calls = 0, shorts = 0
const lines = new Set()
for (const file of process.argv.slice(3)) {
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) if (line) lines.add(line)
}
for (const line of [...lines].sort()) {
  const [words, textString, inputs, margin, wanted, [wide, median, count, work], largest, errors, rows] =
    JSON.parse(line, (k, v, ctx) => typeof v === 'number' ? BigInt(ctx.source) : v)
  const text = Buffer.from(textString, 'utf8')
  const { r, p, s, rounds } = report(words, text, inputs.map(Number), margin, wanted)
  refusals(words, text, inputs.map(Number), margin, wanted)
  shorts += rounds
  const span = (bytes, word) => {
    const start = Number(word >> 32n)
    return bytes.subarray(start, start + Number(word & 0xffffffffn)).toString('utf8')
  }
  assert.deepEqual(r.slice(0, 5), [wide, median, count, BigInt(largest.length), BigInt(errors.length)])
  assert.deepEqual(r.slice(6, 11), work)
  const leaders = largest.length
  for (let j = 0; j < leaders; ++j) {
    assert.equal(span(text, r[11 + 2 * j]), largest[j][0])
    assert.equal(r[12 + 2 * j], largest[j][1])
  }
  for (let j = 0; j < errors.length; ++j) assert.equal(span(s, r[11 + 2 * leaders + j]), errors[j])
  const got = []
  for (let k = 0; k < Number(r[5]);) {
    const active = Number(p[k + 2])
    got.push([span(text, p[k]), p[k + 1], p.slice(k + 3, k + 3 + active)])
    k += 3 + active
  }
  assert.deepEqual(got, rows)
  calls++
}
assert(calls > 0)
console.log(calls, shorts)
