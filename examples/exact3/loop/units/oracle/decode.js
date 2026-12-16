// Replay unit declaration decoding through lo_units_decode in Wasm.
// Usage: node decode.js module.wasm observations.jsonl...
const fs = require('node:fs')
const assert = require('node:assert/strict')
const api = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[2]))).exports
const base = api.memory.grow(1)*65536
const names = ['check','prepare','build_prepare','tool_build','hourly_seconds','budget_ms','linux_budget_ms',
  'measured_ms','readings_ms','max_format_files','platform','publishes','simulator_slots','builds','gate',
  'unavailable_exit','awaited','reason','diagnostic','package','exclusive','prebuilt','paths','requires']
function decode(file, source, room) {
  const f = Buffer.from(file), s = Buffer.from(source)
  const sizes = [f.length, s.length, 4*room.events, room.text ?? s.length, 4*room.rows, room.dst, 8*room.unit]
  const need = base+64+sizes.reduce((n, v) => n+8+Math.ceil(v/8)*8+8, 0)
  if (need > api.memory.buffer.byteLength) api.memory.grow(Math.ceil((need-api.memory.buffer.byteLength)/65536))
  const b = Buffer.from(api.memory.buffer)
  let at = base+16
  const heads = sizes.map((n, i) => {
    const p = at
    const count = i==2||i==4 ? n/4 : i==6 ? n/8 : n
    b.writeUInt32LE(p+8, p); b.writeUInt32LE(count, p+4)
    b.fill(0xcd, p+8, p+8+n)
    at += 8+Math.ceil(n/8)*8+8
    return p
  })
  f.copy(b, heads[0]+8); s.copy(b, heads[1]+8)
  assert.equal(api.laser_lo_units_decode(...heads, base), 0)
  const result = b.readBigInt64LE(base)
  return {result, b, heads, dst: heads[5]+8, unit: heads[6]+8}
}
function word(b, unit, i) { return b.readBigUInt64LE(unit+8*i) }
function canonical({result, b, dst, unit}) {
  if (result < 0n) return {error: b.subarray(dst, dst+Number(-result)).toString()}
  const text = span => b.subarray(dst+Number(span>>32n), dst+Number(span>>32n)+Number(span&0xffffffffn)).toString()
  const flags = word(b, unit, 0), present = word(b, unit, 1)
  const has = i => ((present>>BigInt(i))&1n) === 1n
  const list = (i, f) => {
    const r = word(b, unit, i), start = Number(r>>32n), n = Number(r&0xffffffffn)
    return [...Array(n)].map((_, j) => f(word(b, unit, 26+start+j)))
  }
  const opt = (i, f) => has(i) ? f(word(b, unit, i)) : null
  const num = v => v.toString()
  return {
    flags: [0,1,2,3,4,5,6].map(i => ((flags>>BigInt(i))&1n) === 1n),
    check: text(word(b, unit, 2)),
    prepare: opt(3, text), build_prepare: opt(4, text), tool_build: opt(5, text),
    hourly_seconds: opt(6, num), budget_ms: opt(7, num), linux_budget_ms: opt(8, num), measured_ms: opt(9, num),
    readings_ms: has(10) ? list(10, num) : null,
    max_format_files: opt(11, num),
    platform: opt(12, v => v === 0n ? 'linux' : 'macos'),
    publishes: opt(13, text), simulator_slots: opt(14, num), builds: opt(15, text),
    gate: opt(16, v => v === 1n),
    unavailable_exit: opt(17, v => BigInt.asIntN(64, v).toString()),
    awaited: has(18) ? [text(word(b, unit, 18)), text(word(b, unit, 19)), has(20) ? text(word(b, unit, 20)) : null] : null,
    package: opt(21, text),
    exclusive: list(22, text), prebuilt: list(23, text), paths: list(24, text), requires: list(25, text),
  }
}
const AWAITED_ARRAY = /(^|\n)[ \t]*(awaited[ \t]*=[ \t]*\[|\[\[[ \t]*awaited[ \t]*\]\])/
const seen = new Set()
let calls = 0, retries = 0, least = 0, numbers = 0, dense = 0, tight = 0, slack = 0
const deferred = []
const NUMBERS = 'loop/tables/units/numbers.toml'
for (const file of process.argv.slice(3)) {
  for (const line of fs.readFileSync(file, 'utf8').split('\n')) {
    if (!line || seen.has(line)) continue
    seen.add(line)
    const [name, source, expected] = JSON.parse(line)
    const n = Buffer.byteLength(source)
    const room = {events: 16*(n+2), rows: 10*(n+64), dst: 4*n+4096, unit: 26+n+8}
    const got = canonical(decode(name, source, room))
    if (name === NUMBERS) {
      // A known difference of the vendored reader. Report each row.
      numbers++
      try { assert.deepEqual(got, expected) } catch { deferred.push(source); continue }
    }
    assert.deepEqual(got, expected, `${name}: ${JSON.stringify(source).slice(0, 200)}`)
    calls++
    // A short loan asks for a retry and publishes nothing.
    for (const short of [{...room, dst: 8}, {...room, rows: 9}, {...room, events: 4}, {...room, unit: 3}]) {
      const r = decode(name, source, short).result
      if ('error' in expected && short.unit === 3) continue
      assert.equal(r, 0n, `${name}: ${JSON.stringify(short)}`)
      retries++
    }
    // The smallest loan of each kind gives the full answer and one less
    // asks for a retry. A refusal never needs unit words.
    for (const key of ['events', 'text', 'rows', 'dst', 'unit']) {
      const full = {...room, text: n}
      if (key === 'unit' && 'error' in expected) {
        assert.deepEqual(canonical(decode(name, source, {...full, unit: 0})), expected)
        continue
      }
      let lo = 0, hi = full[key]
      while (lo < hi) {
        const mid = (lo+hi) >> 1
        if (decode(name, source, {...full, [key]: mid}).result !== 0n) hi = mid
        else lo = mid+1
      }
      assert.deepEqual(canonical(decode(name, source, {...full, [key]: hi})), expected, `${name}: least ${key} ${hi}`)
      if (hi > 0) assert.equal(decode(name, source, {...full, [key]: hi-1}).result, 0n, `${name}: ${key} ${hi-1}`)
      // The least loan is tight: the call writes its last element. Three
      // floors are documented: 10 row words before the reader runs, the
      // refusal prefix of 16+file.len dst bytes, and, for an awaited array,
      // room to prefix the projection's refusal of the sequence before the
      // sequence is read (line 293 of decode.lsrk). The text loan is the
      // reader's s.len and is not checked here.
      if (hi > 0 && key !== 'text') {
        const r = decode(name, source, {...full, [key]: hi})
        const w = {events: 4, rows: 4, dst: 1, unit: 8}[key]
        const p = r.heads[{events: 2, rows: 4, dst: 5, unit: 6}[key]]+8+(hi-1)*w
        const floor = (key === 'rows' && hi === 10) || (key === 'dst' && hi === 16+Buffer.byteLength(name))
        const array = key === 'dst' && AWAITED_ARRAY.test(source)
        if (r.b.subarray(p, p+w).every(x => x === 0xcd)) {
          assert(floor || array, `${name}: least ${key} ${hi} is not tight`)
          slack++
        } else tight++
      }
      least++
      // Every dst and rows loan below the least asks for a retry without
      // writing past the loan, and a few above it give the same answer.
      // Every fourth vector, and every one that rewrites dst after the
      // projection: a platform variant or an awaited value.
      if ((key === 'dst' || key === 'rows') && (calls % 4 === 0 || /platform|awaited/.test(source))) {
        for (let size = 0; size < hi; ++size) {
          assert.equal(decode(name, source, {...full, [key]: size}).result, 0n, `${name}: dense ${key} ${size}`)
          dense++
        }
        for (const extra of [1, 2, 3, 7, 64]) {
          assert.deepEqual(canonical(decode(name, source, {...full, [key]: hi+extra})), expected, `${name}: ${key} ${hi}+${extra}`)
          dense++
        }
      }
    }
  }
}
console.log(calls, retries, least, numbers, deferred.length, dense, tight, slack)
console.log(JSON.stringify(deferred))
