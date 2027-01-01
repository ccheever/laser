// growing.mjs SEED CALLS: the same calls to two modules, whose arguments are arrays of ours, parts of them, columns, and what anybody has. The memory of the second grows by a page whenever it takes some
// and behind each call, so all of its arrays lose their elements all the time. Both have to say the same, and to leave the same. js.py runs it.
const { Memory, Instance } = WebAssembly, [seed, calls] = process.argv.slice(2).map(Number)
let grows = false
WebAssembly.Memory = function (x) { return new Memory(grows ? { initial: 130, maximum: 65536 } : x) }
WebAssembly.Instance = function (code, given) {
  const made = new Instance(code, given).exports
  if (!grows) return { exports: made }
  const more = () => given.env.memory.grow(1), own = { ...made }
  own.js_keep = (n) => { more(); return made.js_keep(n) }
  for (const k in made) if (/^(jscall|jscols)_/.test(k)) own[k] = (...a) => { const r = made[k](...a); more(); return r }
  return { exports: own }
}
const M = [await import('./out/growing.mjs?large')]; grows = true; M.push(await import('./out/growing.mjs?small'))
let state = BigInt(seed) * 0x9e3779b97f4a7c15n + 1n
const next = () => { state = BigInt.asUintN(64, state * 6364136223846793005n + 1442695040888963407n); return Number(state >> 33n) }, upto = (n) => next() % n, one = (xs) => xs[upto(xs.length)]
const KINDS = { u32: Uint32Array, u8: Uint8Array, bool: Uint8Array, f64: Float64Array, i16: Int16Array }
const any = (t) => t === 'bool' ? upto(2) : t === 'f64' ? upto(1000) / 8 : t === 'i16' ? upto(65536) - 32768 : upto(t === 'u8' ? 256 : 2 ** 31)
const fill = (x, y, t) => { for (let i = 0; i < x.length; i++) x[i] = y[i] = any(t) }
// What can be handed over: two of each, one for each module.
const pool = [], tables = []
for (const t in KINDS) for (const n of [4, 4, 8, 8, 30, 9000]) {
  const ours = M.map((m) => m.memory.array(KINDS[t], n)); fill(...ours.map((x, i) => M[i].memory.renew(x)), t); pool.push({ t, n, get: (m) => ours[m], now: (m) => M[m].memory.renew(ours[m]), ours: true })
  const theirs = M.map(() => new KINDS[t](n)); fill(...theirs, t); pool.push({ t, n, get: (m) => theirs[m], now: (m) => theirs[m] })
}
for (const n of [0, 1, 4, 8, 3000]) {
  const c = M.map((m) => m.Row.columns(n)); fill(c[0].a, c[1].a, 'u32'), fill(c[0].on, c[1].on, 'bool'); tables.push({ n, c })
  if (n) for (const [k, t] of [['a', 'u32'], ['on', 'bool']]) { const first = c.map((x) => x[k]); pool.push({ t, n, get: (m) => first[m], now: (m) => c[m][k], ours: true }) }
}
let part = false                                            // is a part of ours handed over? Nobody can find that again
const typed = (t, n) => {
  const x = one(pool.filter((x) => (x.t === t || t === 'bool' && x.t === 'bool') && (n === undefined || x.n >= n)))
  if (n === undefined ? upto(4) : x.n === n && upto(5)) return x.get
  const from = upto(x.n - (n ?? 0) + 1), to = n === undefined ? from + upto(x.n - from + 1) : from + n
  return (m) => { if (x.ours) part = true; return x.now(m).subarray(from, to) }
}
const plain = (t, n = upto(6)) => { const xs = Array.from({ length: n }, () => t === 'bool' ? upto(2) === 1 : any(t)); return () => xs }
const words = (t, n) => upto(4) ? typed(t, n) : plain(t, n)
const rows = (edit) => {
  const how = upto(edit ? 2 : 3)
  if (how === 0) { const x = one(tables); return (m) => x.c[m] }
  if (how === 1) { const n = one([1, 4, 8, 30, 9000, 3000]), a = pool.filter((x) => x.t === 'u32' && x.n === n), on = pool.filter((x) => x.t === 'bool' && x.n === n), x = one(a), y = one(on); return (m) => ({ a: x.get(m), on: y.get(m) }) }
  const xs = Array.from({ length: upto(4) }, () => ({ a: any('u32'), on: upto(2) === 1 })); return () => xs
}
const js = { ping: (n) => n * 3 >>> 0 }, text = () => { const s = one(['', 'a', 'Zoë', 'x'.repeat(40), 'y'.repeat(20000)]); return () => s }
const four = () => { const xs = words('u32', 4), n = any('u32'), more = words('u32'); return (m) => ({ xs: xs(m), n, more: more(m) }) }
// The same, and each look at a part of it makes the memory of the second module larger.
const taken = [], bigger = (m) => { if (m) taken.push(M[m].memory.array(Uint8Array, 8)) }
const late = (m, x) => typeof x !== 'object' || ArrayBuffer.isView(x) ? x : Object.defineProperties(Array.isArray(x) ? [] : {}, Object.fromEntries(Object.keys(x).map((k) => [k, { enumerable: true, get() { bigger(m); return late(m, x[k]) } }])))
const kind = () => one(['Left', 'Right', 'Both']), shape = () => one([{ is: 'Dot' }, { is: 'Line', n: any('u32'), on: upto(2) === 1, kind: kind() }]), row = () => ({ a: any('u32'), on: upto(2) === 1 }), some = (f, n = upto(4)) => Array.from({ length: n }, f)
const all = () => {
  const x = { n: any('u32'), on: upto(2) === 1, kind: kind(), shape: shape(), name: one(['', 'a', 'Zoë', 'y'.repeat(300)]), x: any('f64'), far: BigInt(any('u32')) - 7n, row: row(), few: some(kind, 3), rows: some(row), kinds: some(kind), shapes: some(shape) }, xs = words('i16'), four = words('u32', 4)
  return (m) => late(m, { ...x, xs: xs(m), four: four(m) })
}
const CALLS = {
  getters: () => [all(), ((k) => () => k)(kind()), words('u32'), ((x) => (m) => late(m, x))(shape())],
  lists: () => [words('u32'), words('u8'), typed('u32')], fixed: () => [typed('u32', 4), words('u32'), typed('u32', 4)], rows: () => [rows(), rows(true), words('u32')], record_: () => [four(), typed('u32'), words('u32', 4)],
  waits: () => [typed('u32'), typed('f64'), words('u32', 4), () => js], waits_rows: () => [typed('u32', 4), rows(true), words('bool'), () => js], flags: () => [text(), typed('u8'), words('bool'), typed('bool')],
  halves: () => [typed('i16'), words('i16', 8), words('i16')], twice: () => [typed('u32'), typed('u32')],
}
const say = (m, f, args) => { try { return String(M[m][f](...args.map((x) => x(m)))) } catch (e) { return `${e.name}: ${e.message}` } finally { while (taken.length) M[m].memory.free(taken.pop()) } }
const bytes = (x) => Buffer.from(x.buffer, x.byteOffset, x.byteLength), same = (a, b) => a.length === b.length && Buffer.compare(bytes(a), bytes(b)) === 0
const differ = () => !pool.every((x) => same(x.now(0), x.now(1))) || !tables.every(({ c: [a, b] }) => same(a.a, b.a) && same(a.on, b.on))
const meet = (x) => x.replace(/: .* is the same memory as .*,/, ': two are the same memory,')      // of three it may name any two
const LOST = 'It shows the memory of this module as it was before it grew, so make it anew, from what memory.renew gives'
let wrong = 0, lost = 0, refused = 0, ran = 0
if (differ()) throw new Error('they begin differently')
for (let i = 0; i < calls && wrong < 5; i++) {
  const f = one(Object.keys(CALLS)), args = CALLS[f]()
  part = false
  const small = say(1, f, args), gone = part && small.endsWith(LOST), large = gone ? small : say(0, f, args)
  if (meet(large) !== meet(small) || differ()) wrong++, console.log(`call ${i}, ${f}: ${large}\n   and if the memory grows: ${small}${differ() ? ', and the arrays differ' : ''}`)
  gone ? lost++ : large.includes('Error') ? refused++ : ran++
}
console.log(`${calls} calls: ${ran} ran, ${refused} were refused by both, ${lost} had a part that got lost, ${wrong} wrong`)
process.exitCode = wrong ? 1 : 0
