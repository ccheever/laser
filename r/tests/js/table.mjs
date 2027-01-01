// Every kind of value, handed over and given back, with odd ones among them. The same file runs in Node, Bun and Ibex:
//
//     python3 r/laser.py build r/tests/js/kinds.lsr --wasm OUT && cp r/tests/js/table.mjs OUT && node OUT/table.mjs [COUNT]
//     cargo test --offline --features shared --test table          in one/js/bridge
//
// Below is a model of the rules of LLP 0068.012, written from the text and not from the code: `want` says for a type and a value what a function
// gets, or what is wrong with it. A cell is a function, and each gets COUNT random values, the same ones in every host. All that it gives or
// throws is compared with the model, word for word.
import * as S from './kinds.mjs'

const node = typeof process === 'object', ibex = !node && typeof globalThis.laser === 'object'
const COUNT = Number((node && process.argv[2]) || globalThis.COUNT || 10000), ONLY = (node && process.argv[3]) || globalThis.ONLY || ''
const W = { u8: Uint8Array, u16: Uint16Array, u32: Uint32Array, u64: BigUint64Array, i8: Int8Array, i16: Int16Array, i32: Int32Array, i64: BigInt64Array, f32: Float32Array, f64: Float64Array }
const RANGE = { u8: [0, 255], u16: [0, 65535], u32: [0, 4294967295], i8: [-128, 127], i16: [-32768, 32767], i32: [-2147483648, 2147483647] }
const list = (of) => ({ list: of }), array = (of, n) => ({ array: of, n })
const T = {
  Point: { x: 'f32', y: 'f32' }, Tight: { n: 'u8', price: 'f64', big: 'u64', low: 'i16' }, Row: { id: 'u32', price: 'f64', qty: 'f32', active: 'bool' },
  Small: { a: 'i8', b: 'u16', c: 'i32' }, Size: { y: 'f32', x: 'f32' }, Pair: { a: 'Point', b: 'Size' },
  Deep: { at: 'Point', ok: 'bool', id: 'i64', why: 'Fault', tight: 'Tight', corners: array('Point', 3) },
  Person: { name: 'text', scores: list('f64'), rows: list('Row'), tags: list('text'), value: 'Value', flags: list('bool') },
}
const SUMS = { Fault: ['Missing', 'Full', 'Late'], Value: { Nothing: {}, Int: { n: 'i64' }, Text: { t: 'text' }, At: { p: 'Point', xs: list('f32') }, Both: { a: 'bool', b: 'bool' } } }

// Numbers by chance, the same ones in every host.
let seed = 1
const next = () => { seed = seed + 0x6d2b79f5 | 0; let t = Math.imul(seed ^ seed >>> 15, 1 | seed); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return (t ^ t >>> 14) >>> 0 }
const upto = (n) => next() % n, one = (xs) => xs[upto(xs.length)], often = (n) => upto(n) !== 0
let odd = 0                                                 // how often something odd is put in: one in so many

// The model.
class Bad { constructor(path, what) { this.path = path, this.what = what } }
const bad = (path, wanted, v) => { throw new Bad(path, `expected ${wanted}, found ${name(v)}`) }
const proxies = new WeakSet()
function name(v) {
  if (typeof v === 'number') return Object.is(v, -0) ? '-0' : `${v}`
  if (typeof v === 'bigint') return `${v}n`
  if (typeof v === 'string') return v.length > 40 ? 'a long string' : whole(v) ? `'${v}'` : 'a string with half of a letter in it'
  if (v === null || v === undefined || typeof v === 'boolean') return `${v}`
  if (typeof v !== 'object') return `a ${typeof v}`
  if (ibex && proxies.has(v)) return 'a proxy'
  for (const k in W) if (v instanceof W[k]) return W[k].name
  return Array.isArray(v) ? 'an array' : 'an object'
}
const GETTER = 'this is worked out by a getter, and none runs in Ibex. { ...it } has what it gives'
/** A field, as JavaScript reads it. Ibex reads data and runs nothing. */
function read(o, k, path) {
  if (ibex) for (let p = o; p; p = Object.getPrototypeOf(p)) {
    const d = Object.getOwnPropertyDescriptor(p, k)
    if (d?.get || d?.set) throw new Bad(path, GETTER)
    if (d) break
  }
  return o[k]
}
const quoted = (names) => names.map((x) => `'${x}'`).join(', ').replace(/, ([^,]*)$/, ' or $1')
const WANTED = { bool: 'true or false', text: 'a string', f32: 'a number', f64: 'a number', u64: 'a bigint from 0 to 2n ** 64n - 1n', i64: 'a bigint from -(2n ** 63n) to 2n ** 63n - 1n' }
for (const k in RANGE) WANTED[k] = `a whole number from ${RANGE[k][0]} to ${RANGE[k][1]}`
function want(t, v, path = '') {
  if (RANGE[t]) { if (typeof v !== 'number' || !Number.isInteger(v) || Object.is(v, -0) || v < RANGE[t][0] || v > RANGE[t][1]) bad(path, WANTED[t], v); return v }
  if (t === 'f64' || t === 'f32') { if (typeof v !== 'number') bad(path, WANTED[t], v); return t === 'f32' ? Math.fround(v) : v }
  if (t === 'u64') { if (typeof v !== 'bigint' || v < 0n || v >= 1n << 64n) bad(path, WANTED[t], v); return v }
  if (t === 'i64') { if (typeof v !== 'bigint' || v < -(1n << 63n) || v >= 1n << 63n) bad(path, WANTED[t], v); return v }
  if (t === 'bool') { if (typeof v !== 'boolean') bad(path, WANTED[t], v); return v }
  if (t === 'text') { if (typeof v !== 'string') bad(path, WANTED[t], v); if (!whole(v)) throw new Bad(path, 'this string has half of a letter in it, which UTF-8 cannot say'); return v }
  if (Array.isArray(SUMS[t])) { if (!SUMS[t].includes(v)) bad(path, quoted(SUMS[t]), v); return v }
  if (T[t]) {
    if (typeof v !== 'object' || v === null || ibex && proxies.has(v)) bad(path, `an object, a ${t}`, v)
    const out = {}
    for (const k in T[t]) out[k] = want(T[t][k], read(v, k, `${path}.${k}`), `${path}.${k}`)
    return out
  }
  if (SUMS[t]) {
    if (typeof v !== 'object' || v === null || ibex && proxies.has(v)) bad(path, `an object, a ${t}`, v)
    const is = read(v, 'is', `${path}.is`), parts = typeof is === 'string' && Object.hasOwn(SUMS[t], is) ? SUMS[t][is] : bad(`${path}.is`, quoted(Object.keys(SUMS[t])), is), out = { is }
    for (const k in parts) out[k] = want(parts[k], read(v, k, `${path}.${k}`), `${path}.${k}`)
    return out
  }
  return many(t, v, path)
}
const whole = (s) => { for (let i = 0; i < s.length; i++) { const c = s.charCodeAt(i); if (c >= 0xd800 && c < 0xdc00 && s.charCodeAt(i + 1) >= 0xdc00 && s.charCodeAt(i + 1) < 0xe000) i++; else if (c >= 0xd800 && c < 0xe000) return false } return true }
const utf8 = (s) => Uint8Array.from([...s].flatMap((c) => {           // not every Ibex has a TextEncoder
  const n = c.codePointAt(0), part = (by) => 128 | (n >> by) & 63
  return n < 128 ? [n] : n < 2048 ? [192 | n >> 6, part(0)] : n < 65536 ? [224 | n >> 12, part(6), part(0)] : [240 | n >> 18, part(12), part(6), part(0)]
}))
const lost = new WeakSet()                                  // typed arrays whose memory is gone, or too short for them
function many(t, v, path) {
  const of = t.list ?? t.array, A = W[of] ?? (of === 'bool' && t.list ? Uint8Array : undefined), n = t.n, a = A && `a ${A.name}`
  const words = { u8: 'whole numbers', bool: 'booleans', text: 'strings', u64: 'bigints', i64: 'bigints' }[of] ?? (W[of] ? 'numbers' : of)
  const wanted = n ? `${W[of] ? `${a} or ` : ''}an array with ${n} elements` : `an array of ${words}${A ? `, or ${a}` : ''}${of === 'u8' ? ' or a string' : ''}`
  if (Array.isArray(v) && !(ibex && proxies.has(v))) {
    if (n && v.length !== n) bad(path, wanted, v)
    const out = []
    for (let i = 0; i < v.length; i++) out.push(want(of, read(v, i, `${path}[${i}]`), `${path}[${i}]`))
    return W[of] ? W[of].from(out) : out
  }
  if (of === 'u8' && t.list && typeof v === 'string') { want('text', v, path); return utf8(v) }
  if (!A || !(v instanceof A) || ibex && proxies.has(v)) bad(path, wanted, v)
  if (n && v.length !== n) bad(path, wanted, v)
  if (lost.has(v)) throw new Bad(path, 'the memory of this typed array is gone, or shorter than it was')
  if (of !== 'bool') return new A(v)
  return Array.from(v, (x, i) => { if (x > 1) bad(`${path}[${i}]`, '0 or 1', x); return x === 1 })
}

// Everything that can be seen of a value, as text.
function show(v) {
  if (typeof v === 'number') return Object.is(v, -0) ? '-0' : `${v}`
  if (typeof v === 'bigint') return `${v}n`
  if (typeof v === 'string') return JSON.stringify(v)
  if (typeof v === 'symbol' || typeof v === 'function') return typeof v
  if (typeof v !== 'object' || v === null) return `${v}`
  if (ArrayBuffer.isView(v)) return `${name(v)}[${Array.from({ length: v.length ?? 0 }, (_, i) => show(v[i]))}]`
  if (Array.isArray(v)) return `[${v.map(show)}]`
  return `{${Object.keys(v).map((k) => `${k}: ${show(v[k])}`)}}`
}

// Values by chance.
const BOTH = [0, 1, -1, 2, 7, 127, 128, 255, 256, -128, -129, 32767, 32768, 65535, 65536, 2 ** 28 - 1, 2 ** 28, -(2 ** 28), 2 ** 31 - 1, 2 ** 31, -(2 ** 31), 2 ** 32 - 1, 2 ** 32, 2 ** 53, 2 ** 53 + 2, -(2 ** 53)]
const REAL = [0.5, 0.1, -0, NaN, Infinity, -Infinity, 1e300, 5e-324, 1e21, 1e-7, 16777217, 3.4028235677973366e38, 1.401298464324817e-45]
const LARGE = [0n, 1n, -1n, 2n ** 63n - 1n, 2n ** 63n, -(2n ** 63n), -(2n ** 63n) - 1n, 2n ** 64n - 1n, 2n ** 64n, 2n ** 128n, 2n ** 128n - 1n, 2n ** 160n - 1n, 12345678901234567890n]
const TEXTS = ['', 'a', 'Ann', 'price', 'Zo\u00eb', '\ud83d\ude00', '\u0000', '\ufeffx', 'x'.repeat(23), 'x'.repeat(24), 'y'.repeat(63) + '\u20ac', 'z'.repeat(200), '\u20ac'.repeat(30), 'Missing', 'e\u0301']
const HALVES = ['\ud800', 'a\udc00b', '\udc00\ud800', 'x'.repeat(70) + '\ud83d', '\ud83d\ud83d\ude00']
class Thing { constructor() { this.x = 1, this.y = 2 } }
const ODD = [
  () => one(BOTH), () => one(REAL), () => one(LARGE), () => one(TEXTS), () => one(HALVES), () => undefined, () => null, () => true, () => '1', () => ({}), () => [], () => [1, , 3], () => () => 1, () => Symbol('s'),
  () => new Date(0), () => new Map([['x', 1]]), () => new ArrayBuffer(8), () => new DataView(new ArrayBuffer(8)), () => new Thing(), () => ({ is: 'Int', n: 1n }), () => ({ is: 'constructor' }), () => /x/, () => new Error('x'),
  () => new (one(Object.values(W)))(3), () => ({ length: 2, 0: 1, 1: 2 }), () => Object(1), () => Object('s'),
]
/** A whole number that is a little too small or too large, which is what somebody is most likely to let through. */
const outside = (low, high) => upto(2) ? high + 1 + upto(high - low + 1) : low - 1 - upto(high - low + 1)
function some(t) {
  if (odd && !often(odd)) return RANGE[t] && upto(2) ? outside(...RANGE[t]) : (t === 'u64' || t === 'i64') && upto(2) ? one(LARGE) : one(ODD)()
  if (RANGE[t]) { const [low, high] = RANGE[t]; return upto(3) ? low + next() % (high - low + 1) : Math.min(high, Math.max(low, one(BOTH))) }
  if (t === 'f64') return upto(3) ? (next() - 2 ** 31) / 2 ** upto(40) : one([...BOTH, ...REAL])
  if (t === 'f32') return upto(3) ? Math.fround((next() - 2 ** 31) / 2 ** upto(40)) : one([...BOTH, ...REAL])
  if (t === 'u64') return upto(3) ? BigInt(next()) << BigInt(upto(33)) | BigInt(next()) : one(LARGE.filter((x) => x >= 0n && x < 2n ** 64n))
  if (t === 'i64') return upto(3) ? BigInt.asIntN(64, BigInt(next()) << BigInt(upto(33)) | BigInt(next())) : one(LARGE.filter((x) => BigInt.asIntN(64, x) === x))
  if (t === 'bool') return upto(2) === 1
  if (t === 'text') return upto(2) ? one(TEXTS) : Array.from({ length: upto(30) }, () => String.fromCodePoint(one([65 + upto(26), 0xe4, 0x20ac, 0x1f600 + upto(50)]))).join('')
  if (Array.isArray(SUMS[t])) return one(SUMS[t])
  if (T[t]) return object(T[t], {})
  if (SUMS[t]) { const is = one(Object.keys(SUMS[t])); return object(SUMS[t][is], { is }) }
  const of = t.list ?? t.array, n = t.n ?? (often(4) ? upto(6) : upto(40)), A = W[of] ?? (of === 'bool' && t.list ? Uint8Array : undefined)
  if (A && upto(2)) return typed(A, n, of)
  if (of === 'u8' && t.list && !upto(4)) return some('text')
  const xs = Array.from({ length: n }, () => some(of))
  if (odd && !often(odd)) wrap(xs)
  return odd && !often(odd) ? proxy(xs) : xs
}
const proxy = (v) => { const p = new Proxy(v, {}); proxies.add(p); return p }
/** An object with these fields, as somebody else might have made it. */
function object(fields, out) {
  const names = Object.keys(fields), strange = odd && !upto(4)
  if (strange && upto(2)) for (let i = names.length; i-- > 1;) { const j = upto(i + 1), k = names[i]; names[i] = names[j], names[j] = k }
  for (const k of names) out[k] = some(fields[k])
  if (!strange) return out
  const k = one([...names, 'more'])
  switch (upto(11)) {
    case 9: { const more = {}; for (let i = upto(40); i >= 0; i--) more[`more${i}`] = i; return Object.assign(more, out) }      // so its fields come after many others
    case 0: return { more: 1n, ...out, others: new Map() }                        // fields that nobody asked for
    case 1: delete out[k]; return out
    case 2: { const v = out[k]; Object.defineProperty(out, k, { get: () => v, enumerable: true }); return out }
    case 3: { const v = out[k]; Object.defineProperty(out, k, { value: v, enumerable: false }); return out }
    case 4: return Object.create(out)
    case 5: return Object.assign(Object.create(null), out)
    case 6: { const v = out[k]; delete out[k]; class Mine { get [k]() { return v } } return Object.assign(new Mine(), out) }
    case 7: return Object.freeze(out)
    case 8: return proxy(out)
    default: { for (let i = 0; i < 70; i++) out[`more${i}`] = i; for (let i = 0; i < 70; i += 2) delete out[`more${i}`]; return out }      // so many that the engine keeps them in another way
  }
}
function wrap(xs) {
  if (!xs.length) return
  const i = upto(xs.length), v = xs[i]
  switch (upto(4)) {
    case 0: delete xs[i]; break
    case 1: Object.defineProperty(xs, i, { get: () => v }); break
    case 2: xs.more = 1; break
    default: xs[xs.length + upto(3)] = v
  }
}
const SHARED = typeof SharedArrayBuffer === 'function', shared = new WeakSet()
function typed(A, n, of) {
  if (odd && !often(odd)) A = one(Object.values(W))
  const large = A === BigUint64Array || A === BigInt64Array, size = A.BYTES_PER_ELEMENT, t = Object.keys(W).find((k) => W[k] === A), strange = odd && !upto(4) ? upto(6) : 9
  const from = upto(3), bytes = (from + n + upto(3)) * size
  const buffer = strange === 0 && SHARED ? new SharedArrayBuffer(bytes) : strange < 4 ? new ArrayBuffer(bytes, { maxByteLength: bytes + 64 }) : new ArrayBuffer(bytes)
  const xs = strange === 1 ? new A(buffer) : new A(buffer, from * size, n)      // the first of these is as long as its buffer
  if (strange === 0 && SHARED) shared.add(xs)
  for (let i = 0; i < xs.length; i++) xs[i] = of === 'bool' && !large ? upto(2) : some0(t)
  if (of === 'bool' && odd && xs.length && !often(odd)) xs[upto(xs.length)] = large ? 2n : 2
  if (strange === 1 && upto(2)) buffer.resize(upto(bytes / size + 3) * size)
  if (strange === 2 && n && upto(2)) buffer.resize(from * size), lost.add(xs)
  if (strange === 4 && upto(2)) structuredClone0(buffer), lost.add(xs)
  return xs
}
const some0 = (t) => { const was = odd; odd = 0; try { return some(t) } finally { odd = was } }
// Ibex at 59ad00ab frees memory that is in use if a young buffer is detached and its place used again: LLP 0068.012 has the 10 lines that show it, without
// any Laser. A collection before each detaching keeps that out of this test. Without `collect` here, this test finds it.
const structuredClone0 = (b) => { globalThis.collect?.(); return b.transfer ? b.transfer() : structuredClone(b, { transfer: [b] }) }

// Cells.
let failed = 0
const lines = []
const attempt = (f, on) => {
  try { return show(f()) } catch (e) {
    if (e instanceof Bad) return `throws TypeError: ${on}: ${e.path === null ? '' : `x${e.path}: `}${e.what}`
    return `throws ${e.name}: ${e.message}${e.why === undefined ? '' : ` why ${e.why}`}`
  }
}
function cell(title, turn) {
  if (!title.includes(ONLY)) return
  seed = 7
  for (const c of title) seed = Math.imul(seed ^ c.charCodeAt(0), 16777619)
  let fine = 0, wrong = 0
  for (let i = 0; i < COUNT; i++) {
    odd = one([0, 0, 5, 50, 500])
    const [got, wanted, about] = turn(i)
    if (got !== wanted && wrong++ < 3) lines.push(`${title}: turn ${i}: ${about?.() ?? ''}\n   gives  ${got.slice(0, 600)}\n   wanted ${wanted.slice(0, 600)}`)
    if (!got.startsWith('throws')) fine++
  }
  failed += wrong
  lines.push(`${wrong ? 'WRONG ' : ''}${title.padEnd(34)} ${COUNT} values, ${(100 * fine / COUNT).toFixed(0).padStart(3)}% fine`)
}
const seen = (v) => { try { return show(v) } catch { return '?' } }
const echo = (f, t, make = () => some(t)) => cell(f, () => { const v = make(), wanted = attempt(() => want(t, v), f); return [attempt(() => S[f](v), f), wanted, () => seen(v)] })

for (const t of [...Object.keys(W), 'bool', 'Fault', 'text', 'Point', 'Tight', 'Row', 'Deep', 'Value', 'Person', 'Small']) echo(`echo_${t}`, t)
echo('echo_f32_16', array('f32', 16)), echo('echo_u64_3', array('u64', 3)), echo('echo_bool_5', array('bool', 5)), echo('echo_Row_2', array('Row', 2))
for (const t of [...Object.keys(W), 'bool', 'Fault', 'text', 'Deep', 'Value', 'Person']) echo(`echo_list_${t}`, list(t))

// Lists of records, as objects or as columns.
const kindOf = (t) => t === 'bool' ? Uint8Array : W[t]
/** Columns with these rows: ours, or arrays of anybody. */
function columns(t, n) {
  const rows = Array.from({ length: n }, () => some0(t)), c = upto(2) ? S[t].columns(n) : {}
  const made = c instanceof Object && Object.keys(c).length > 0
  if (!made && !upto(3)) for (let i = upto(40); i; i--) c['more' + i] = i           // so the columns lie elsewhere in an engine
  for (const k in T[t]) {
    if (!made) c[k] = typed(kindOf(T[t][k]), n, T[t][k])
    if (c[k] instanceof kindOf(T[t][k]) && !lost.has(c[k])) rows.forEach((r, i) => { if (i < c[k].length) c[k][i] = r[k] })
  }
  if (made) mine.push(c)
  if (odd && !often(5)) { const bools = Object.keys(T[t]).filter((k) => T[t][k] === 'bool' && c[k] instanceof Uint8Array); if (bools.length && n) c[bools[0]][upto(n)] = 1 + upto(3) }
  if (made || !odd || often(5)) return c
  const k = one(Object.keys(T[t]))
  if (upto(3)) c[k] = one([() => undefined, () => [1, 2], () => new Uint16Array(n), () => c.price, () => new (kindOf(T[t][k]))(n + 1), () => new (kindOf(T[t][k]))(n >> 1)])()
  else { const v = c[k]; Object.defineProperty(c, k, { get: () => v, enumerable: true }) }
  return c
}
const mine = []                                             // columns of ours, which have to be given back
const over = () => { while (mine.length) S.memory.free(mine.pop()) }
const isColumns = (v) => typeof v === 'object' && v !== null && !Array.isArray(v) && !Object.values(W).some((A) => v instanceof A) && !(ibex && proxies.has(v))
function wantColumns(t, v, path = '', change = false) {
  const cols = {}
  let n, first
  for (const k in T[t]) {
    const A = kindOf(T[t][k]), at = `${path}.${k}`, x = read(v, k, at)
    if (!(x instanceof A)) bad(at, `a ${A.name}`, x)
    if (change && shared.has(x)) throw new Bad(at, 'this memory is shared, so somebody else could write to it at the same time')
    if (lost.has(x)) throw new Bad(at, 'the memory of this typed array is gone, or shorter than it was')
    if (T[t][k] === 'bool') x.forEach((b, i) => { if (b > 1) bad(`${at}[${i}]`, '0 or 1', b) })
    n ??= x.length, first ??= k
    if (x.length !== n) throw new Bad(at, `expected ${n} elements, as in ${first}, found ${x.length}`)
    cols[k] = Array.from(x, (e) => T[t][k] === 'bool' ? e === 1 : e)
  }
  return Array.from({ length: n }, (_, i) => Object.fromEntries(Object.keys(T[t]).map((k) => [k, cols[k][i]])))
}
const rowsOf = (t, v) => isColumns(v) ? wantColumns(t, v) : Array.isArray(v) && !(ibex && proxies.has(v)) ? want(list(t), v) : bad('', `an array of ${t}, or columns of ${t}`, v)
for (const [f, t] of [['echo_list_Row', 'Row'], ['echo_list_Point', 'Point'], ['echo_list_Tight', 'Tight'], ['echo_list_Small', 'Small'], ['by_field', 'Row'], ['by_place', 'Tight']]) {
  for (const how of ['objects', 'columns']) cell(`${f} ${how}`, () => {
    const v = how === 'objects' ? some(list(t)) : columns(t, often(4) ? upto(6) : upto(40)), wanted = attempt(() => rowsOf(t, v), f), got = attempt(() => S[f](v), f)
    over()
    return [got, wanted, () => seen(v)]
  })
}
// This has to be the first one: whoever refused something before that would hide it.
cell('a call after one that was refused', () => {
  const js = { done() { try { S.half(new Uint32Array(3), 1) } catch (e) { S.on_the_stack(1000) } } }      // what stops in the middle leaves the stack of the one that waits as it is
  return [`${attempt(() => S.over_a_call('x', js))} ${attempt(() => S.over_a_call(5, js))}`, "throws TypeError: over_a_call: n: expected a whole number from 0 to 4294967295, found 'x' 2021"]
})
// The memory grows while a function waits for JavaScript. All arrays in it lose it then, but what they showed lies where it was. This module is another one, because there is only room to grow once.
const G = ibex ? S : await import('./kinds.mjs?grown')
let grown = ibex
cell('the memory grows in a call', () => {
  odd = 0
  const n = upto(6), rows = G.Row.columns(n), take = (A, k) => ibex || !grown || upto(2) ? new A(k) : G.memory.array(A, k), now = (xs) => { try { return G.memory.renew(xs) } catch { return xs } }
  for (let i = 0; i < n; i++) rows.id[i] = next(), rows.active[i] = upto(2)
  const before = Array.from({ length: n }, (_, i) => [rows.id[i], rows.active[i]]), some = grown === false, xs = some ? G.memory.array(Float64Array, 4) : take(Float64Array, 4), four = some ? G.memory.array(Uint32Array, 4) : take(Uint32Array, 4)
  const js = { done() { if (some) { const b = G.bag(new Uint32Array(0)); b.bag_room(3e8), b.end(), grown = true } } }
  const got = attempt(() => G.rows_turned(rows, xs, four, js))
  const all = `${got} ${show(Array.from({ length: n }, (_, i) => [rows.id[i], rows.active[i]]))} ${show([...now(xs)])} ${show([...now(four)])}`
  if (!ibex) for (const x of [rows, now(xs), now(four)]) try { G.memory.free(x) } catch { /* one of JavaScript */ }
  return [all, `undefined ${show(before.map(([id, on]) => [(id + 1) >>> 0, 1 - on]))} ${show([0, 1, 2, 3].map((i) => i < n ? i + 0.5 : 0))} ${show([7, 7, 7, 7])}`]
})
if (!ibex) cell('one of the arrays is gone after a call', () => {
  const rows = G.Row.columns(1), xs = new Float64Array(1), four = new Uint32Array(4)
  const got = attempt(() => G.rows_turned(rows, xs, four, { done() { structuredClone0(xs.buffer) } })), all = `${got} ${rows.id[0]} ${four}`      // the others have what was changed
  G.memory.free(rows)
  return [all, 'throws TypeError: an array that was lent for a change has lost its memory, or has another length now 1 7,7,7,7']
})
for (const how of ['objects', 'columns']) cell(`from_on ${how}`, () => {
  odd = 0
  const v = how === 'objects' ? some(list('Row')) : columns('Row', upto(30)), all = rowsOf('Row', v), from = upto(all.length + 1)
  return [attempt(() => S.from_on(v, from)), show(all.slice(from))]
})
cell('turn_from', () => {
  odd = 0
  const v = columns('Row', upto(30)), all = rowsOf('Row', v), from = upto(all.length + 1)
  return [attempt(() => S.turn_from(v, from)) + show(rowsOf('Row', v)), `undefined${show([...all.slice(0, from), ...all.slice(from).reverse()])}`]
})
for (const how of ['objects', 'columns']) cell(`one row of ${how}`, () => {
  odd = 0
  const v = how === 'objects' ? some(list('Row')) : columns('Row', upto(30)), all = rowsOf('Row', v), i = upto(all.length + 3)
  return [`${attempt(() => S.row_or(v, i))}, ${i < all.length ? attempt(() => S.row_at(v, BigInt(i))) : ''}`, i < all.length ? `${show(all[i].price)}, ${show(all[i].price)}` : '-7, ']
})
cell('row_put', () => {
  odd = 0
  const v = columns('Row', 1 + upto(30)), all = rowsOf('Row', v), i = upto(all.length), by = some('Row')
  all[i] = want('Row', by)
  return [attempt(() => S.row_put(v, BigInt(i), by)) + show(rowsOf('Row', v)), `undefined${show(all)}`]
})
// One object as two kinds of record, whose fields have the same names in another order.
echo('echo_list_Pair', list('Pair'), () => Array.from({ length: upto(5) }, () => { const a = some('Point'), b = upto(2) ? a : some('Point'); return { a, b } }))
// A list that says it is much longer than it is. It could say four billion, but whoever breaks this should not lose the machine: that took 45 GB.
cell('a list with holes', () => {
  const [f, one0] = one([['echo_list_Pair', { a: { x: 1, y: 2 }, b: { x: 1, y: 2 } }], ['echo_list_f64', 1], ['echo_list_text', 'a']]), xs = [one0]
  xs.length = 2 ** 24 + upto(1000)
  return [attempt(() => S[f](xs)), `throws TypeError: ${f}: x[1]: expected something in each place, found undefined`]
})

// What may be changed, in place. After a stop, what was written stays.
const inside = []                                           // arrays that lie where the library sees them
const ours = (A, n) => { const xs = S.memory.array(A, n); inside.push(xs); return xs }
const leave = () => { while (inside.length) S.memory.free(inside.pop()) }
function wantLent(t, v, n) {
  const A = kindOf(t), wanted = `a ${A.name}${n ? ` with ${n} elements` : ''}, because this may change`
  if (!(v instanceof A) || n && v.length !== n) bad('', wanted, v)
  if (shared.has(v)) throw new Bad('', 'this memory is shared, so somebody else could write to it at the same time')
  if (lost.has(v)) throw new Bad('', 'the memory of this typed array is gone, or shorter than it was')
  if (t === 'bool') v.forEach((x, i) => { if (x > 1) bad(`[${i}]`, '0 or 1', x) })
}
const lendable = (t, n) => {
  if (odd && !often(odd)) return some(list(t))
  const xs = typed(kindOf(t), n, t)
  return !upto(3) && xs instanceof kindOf(t) && !lost.has(xs) ? (() => { const at = ours(kindOf(t), xs.length + 2); at.set(xs, 1); return at.subarray(1, 1 + xs.length) })() : xs
}
const after = (v) => ` and then ${v instanceof Object ? show(v) : ''}`
for (const t of [...Object.keys(W), 'bool', 'f32_16', 'bool_5']) cell(`turn_${t}`, () => {
  const [of, n] = [t.split('_')[0], Number(t.split('_')[1]) || 0], v = lendable(of, n && often(8) ? n : upto(3) ? upto(6) : upto(100)), was = seen(v)
  const wanted = attempt(() => { wantLent(of, v, n) }, `turn_${t}`)
  const then = wanted.startsWith('throws') ? after(v) : after(kindOf(of).from(v).reverse())
  const got = attempt(() => S[`turn_${t}`](v)) + after(v)
  leave()
  return [got, wanted + then, () => was]
})
for (const [f, t] of [['turn_Row', 'Row'], ['turn_flat', 'Row'], ['turn_Tight', 'Tight']]) cell(f, () => {
  const v = odd && !often(odd) ? some(list(t)) : columns(t, upto(3) ? upto(6) : upto(60)), was = seen(v)
  let same = null
  const all = isColumns(v) ? Object.keys(T[t]).filter((k) => !Object.getOwnPropertyDescriptor(v, k)?.get && ArrayBuffer.isView(v[k])) : []
  for (const a of all) for (const b of all) if (a < b && v[a] === v[b] && v[a].length) same = 1      // one array for two columns
  let rows
  const wanted = attempt(() => { if (!isColumns(v)) bad('', `columns of ${t}`, v); rows = wantColumns(t, v, '', true) }, f)
  if (same && !wanted.startsWith('throws')) { over(); return [attempt(() => S[f](v)).replace(/x\.\w+ is the same memory as x\.\w+/, 'same').replace(/^throws.*(same, and one of them may change)$/, '$1') , 'same, and one of them may change', () => was] }
  const got = attempt(() => S[f](v)) + (rows ? show(wantColumns(t, v)) : '')
  over()
  return [got, wanted + (rows ? show(rows.reverse()) : ''), () => was]
})
const stopped = (line) => `throws Error: stopped: the assert is false, kinds.lsr:${line}`
const LINES = {}                                            // where the asserts are, which each host finds in the first message
const where = (f, text) => { LINES[f] ??= text.match(/:(\d+)( and|$|\{|\[)/)?.[1]; return stopped(LINES[f]) }
cell('half', () => {
  odd = 0
  const v = lendable('u32', upto(40)), n = upto(50), wanted = Uint32Array.from(v, (x, i) => i < n ? x + 1 : x)
  const got = attempt(() => S.half(v, n), 'half'), stops = v.length > n
  const r = [got + after(v), (stops ? where('half', got) : 'undefined') + after(wanted)]
  leave()
  return r
})
cell('half_rows', () => {
  odd = 0
  const v = columns('Row', upto(40)), n = upto(50), rows = wantColumns('Row', v).map((r, i) => i < n ? { ...r, id: (r.id ^ 1) >>> 0 } : r)
  const got = attempt(() => S.half_rows(v, n)), all = show(wantColumns('Row', v)), stops = rows.length > n
  over()
  return [got + all, (stops ? where('half_rows', got) : 'undefined') + show(rows)]
})
cell('add_to', () => {
  odd = 0
  const n = upto(20), all = upto(2) ? ours(Float64Array, 60) : new Float64Array(60)
  all.forEach((_, i) => { all[i] = some('f64') })
  const a = upto(60 - n), b = upto(60 - n), x = all.subarray(a, a + n), y = all.subarray(b, b + n), was = Float64Array.from(all)
  const meet = n && a < b + n && b < a + n
  if (!meet) for (let i = 0; i < n; i++) was[a + i] += was[b + i]
  const got = attempt(() => S.add_to(x, y)) + after(all)
  leave()
  return [got, (meet ? 'throws TypeError: add_to: y is the same memory as x, and one of them may change' : 'undefined') + after(was)]
})

// A value or a fault.
const thrown = (why) => `throws Fault: ${why} why ${why}`
cell('or_word', () => { odd = 0; const x = some('u32'), why = some('Fault'), fails = some('bool'); return [attempt(() => S.or_word(x, why, fails)), fails ? thrown(why) : show(x)] })
for (const t of ['f32', 'f64', 'i8', 'i32', 'i64', 'u64', 'bool']) cell(`or_${t}`, () => { odd = 0; const x = some(t), why = some('Fault'), fails = some('bool'); return [attempt(() => S[`or_${t}`](x, why, fails)), fails ? thrown(why) : show(want(t, x))] })
cell('or_person', () => { odd = 0; const x = some('Person'), why = some('Fault'), fails = some('bool'); return [attempt(() => S.or_person(x, why, fails)), fails ? thrown(why) : show(want('Person', x))] })
cell('or_nothing', () => { odd = 0; const why = some('Fault'), fails = some('bool'); return [attempt(() => S.or_nothing(why, fails)), fails ? thrown(why) : 'undefined'] })

// What JavaScript holds: a few bags, and beside each what it should have.
const bags = []
const fresh = () => { const xs = Array.from({ length: upto(5) }, () => some('u32')), empty = !upto(3); return { bag: empty ? new S.Bag() : S.bag(xs), xs: empty ? [] : xs, names: [], over: false } }
const usable = (b, f) => { if (b.over) throw new TypeError(`${f}: b: this Bag has ended`) }
cell('Bag', () => {
  odd = 0
  while (bags.length < 4) bags.push(fresh())
  const i = upto(4), b = bags[i], c = bags[upto(4)], x = some('u32'), label = some('text')
  const both = (real, model) => [attempt(real), attempt(model)]
  switch (upto(12)) {
    case 0: case 1: case 2: return both(() => b.bag.put(x, label), () => { usable(b, 'put'); b.xs.push(x), b.names.push(label) })
    case 3: return both(() => b.bag.take(), () => {
      usable(b, 'take')
      if (!b.xs.length) throw Object.assign(new Error('Missing'), { name: 'Fault', why: 'Missing' })
      b.xs.pop()
      if (!b.names.length) { b.over = true; throw new Error('stopped: there is no such element, kinds.lsr:' + (LINES.pop ??= bagLine(b))) }
      return b.names.pop()
    })
    case 4: case 5: return both(() => b.bag.all(), () => { usable(b, 'all'); return Uint32Array.from(b.xs) })
    case 6: { const k = upto(8); return both(() => b.bag.at(k), () => { usable(b, 'at'); if (k >= b.xs.length) throw new Error('stopped: there is no such element, kinds.lsr:' + (LINES.at ??= lineOf(() => new S.Bag().at(0)))); return b.xs[k] }) }
    case 7: { const text = attempt(() => b.bag.put_and_stop(x)); return [text, attempt(() => { usable(b, 'put_and_stop'); if (x !== 7) { b.over = true; throw new Error(where('stop', text).slice(14)) } b.xs.push(x) })] }
    case 8: return both(() => b.bag.pour(c.bag), () => {
      if (b.over) throw new TypeError('pour: from: this Bag has ended')
      if (c.over) throw new TypeError('pour: into: this Bag has ended')
      if (b === c) throw new TypeError('pour: into: this is the same as from, and one of them may change')
      c.xs.push(...b.xs), c.names.push(...b.names), b.xs = [], b.names = []
    })
    case 9: return both(() => S.sum_of(x, b.bag), () => { usable(b, 'sum_of'); return b.xs.reduce((a, y) => a + BigInt(y), BigInt(x)) })
    case 10: { const v = one(ODD)(); return both(() => S.sum_of(x, v), () => { throw new TypeError(`sum_of: b: expected a Bag, found ${name(v)}`) }) }
    default: { bags[i] = fresh(); return upto(2) ? both(() => b.bag.end(), () => { b.over = true }) : ['', ''] }      // or it is only let go
  }
})
function lineOf(f) { try { f() } catch (e) { return e.message.match(/:(\d+)$/)?.[1] } }
function bagLine() { return lineOf(() => { const b = S.bag([1]); b.take() }) }

// Functions of JavaScript.
cell('map', () => {
  odd = 0
  const xs = upto(3) ? some(list('f64')) : ours(Float64Array, upto(9)).fill(3), stop = upto(3) ? -1 : upto(8), kind = upto(3)      // also one that lies where S could read it
  let calls = 0, done = 0
  const js = { done() { done++ }, each(x, i) {
    if (this !== js) throw new Error('this')
    if (i === stop) { if (kind === 0) throw new RangeError('mine'); if (kind === 1) return '5'; try { S.half(new Uint32Array(3), 1) } catch (e) { calls += 100 } }
    if (i === 2) calls += S.map([1, 2], { done() {}, each: (y) => y + 1 })[1]      // a call inside of a call
    if (i + 1 < xs.length) xs[i + 1] = 99                   // too late: S has what was there when it was called
    return calls++, x * 2 + i
  } }
  let n = 0, model
  if (stop >= 0 && stop < xs.length && kind < 2) model = kind ? "throws TypeError: each: what it gave: expected a number, found '5'" : 'throws RangeError: mine'
  else model = show(Float64Array.from(xs, (x, i) => x * 2 + i))
  const got = attempt(() => S.map(xs, js))
  leave()
  return [`${got} ${got.startsWith('throws') ? 0 : done}`, `${model} ${model.startsWith('throws') ? 0 : 1}`]
})
for (const f of ['map_in_place', 'map_three']) cell(f, () => {
  odd = 0
  const xs = lendable('f64', f === 'map_three' ? 3 : upto(9)), stop = upto(3) ? -1 : upto(8), seen = [], was = Array.from(xs)
  const got = attempt(() => S[f](xs, { each(x, i) { seen.push(xs[i] === x || x !== x); if (i === stop) throw new Error('mine'); xs[0] = 5; return x + 1 } }))
  const stops = stop >= 0 && stop < was.length, wanted = Float64Array.from(was, (x, i) => stops && i >= stop ? x : x + 1)
  const r = [got + after(xs), (stops ? 'throws Error: mine' : 'undefined') + after(wanted)]
  leave()
  return r
})
cell('tell', () => {
  const t = { p: 'Point', name: 'text', xs: list('u16'), why: 'Fault', big: 'u64' }, args = {}
  odd = 0
  for (const k in t) args[k] = some(t[k])
  let got
  const answer = upto(6) ? upto(2) === 1 : one([1, undefined, 'x'])
  const said = attempt(() => S.tell(...Object.values(args), { told(...all) { got = show(all); return answer } }))
  return [`${said} ${got}`, `${typeof answer === 'boolean' ? answer : `throws TypeError: told: what it gave: expected true or false, found ${name(answer)}`} ${show(Object.keys(t).map((k) => want(t[k], args[k])))}`]
})
cell('picked', () => {
  odd = 0
  const x = some('i64'), y = upto(5) ? some('Fault') : 'Mising'
  return [attempt(() => S.picked(x, { pick: (z) => z === x ? y : 'x' })), y === 'Mising' ? "throws TypeError: pick: what it gave: expected 'Missing', 'Full' or 'Late', found 'Mising'" : show(y)]
})
cell('picked without js', () => { odd = 0; const js = one([undefined, null, {}, { pick: 1 }, 5]); return [attempt(() => S.picked(1n, js)), `throws TypeError: picked: js: expected an object with pick, found ${name(js)}`] })
cell('bag_each', () => {
  odd = 0
  const xs = Array.from({ length: 1 + upto(4) }, () => upto(1000)), b = S.bag(xs), how = upto(7)
  const got = attempt(() => b.bag_each({ each(x, i) {
    if (how === 0) b.put(1, 'x')
    if (how === 1) b.all()
    if (how === 2) b.end()
    if (how === 3) throw new Error('mine')
    if (how === 4) return -1
    return x + 1
  } })), then = attempt(() => b.all())
  const busy = 'b: this Bag is in use: a function that was given it is still running'
  const wanted = [`throws TypeError: put: ${busy}`, `throws TypeError: all: ${busy}`, 'throws TypeError: end: this Bag is in use: a function that was given it is still running', 'throws Error: mine', `throws Error: stopped: the number does not fit, kinds.lsr:${LINES.fit ??= got.match(/:(\d+)$/)?.[1]}`][how] ?? 'undefined'
  return [`${got} ${then}`, `${wanted} ${how < 5 ? 'throws TypeError: all: b: this Bag has ended' : show(Uint32Array.from(xs, (x) => x + 1))}`]
})
cell('something else that is held', () => {
  odd = 0
  const b = S.bag([5, 6]), c = new S.Count(), all = S.Bag.prototype.all, step = S.Count.prototype.step
  const v = one([c, {}, Object.create(b), null, undefined, 1, new ArrayBuffer(8), S.Bag.prototype])
  const got = [attempt(() => all.call(v)), attempt(() => step.call(b)), attempt(() => all.call(b)), attempt(() => step.call(c))]
  b.end(), c.end()
  return [got.join('; '), `throws TypeError: all: b: expected a Bag, found ${typeof v === 'object' && v ? 'an object' : v}; throws TypeError: step: c: expected a Count, found an object; ${show(Uint32Array.of(5, 6))}; 1`]
})
cell('bag_look', () => {
  odd = 0
  const xs = Array.from({ length: 1 + upto(4) }, () => upto(1000)), b = S.bag(xs), how = upto(4)
  const got = attempt(() => b.bag_look({ each(x, i) { if (how === 0) b.put(1, 'x'); if (how === 1) return x + b.at(i) + b.bag_look({ each: () => 0 }); if (how === 2) b.end(); return x } })), then = attempt(() => b.all())
  const sum = xs.reduce((a, x) => a + x, 0)
  return [`${got} ${then}`, `${['throws TypeError: put: b: this Bag is in use: a function that was given it is still running', show(2 * sum), 'throws TypeError: end: this Bag is in use: a function that was given it is still running', show(sum)][how]} ${show(Uint32Array.from(xs))}`]
})
// Small numbers in lanes.
cell('moved', () => {
  odd = 0
  const by = Uint8Array.from({ length: 16 + upto(50) }, () => upto(256)), xs = Uint16Array.from(by, () => upto(65536)), few = by.slice(0, 16), a = new Uint8Array(by.length), b = new Uint16Array(by.length), c = new Uint8Array(16)
  S.moved(by, a), S.moved_sums(xs, b), S.moved_lanes(few, c)
  return [[a, b, c].map(show).join('; '), [by.map((x) => 200 >> (x & 7)), xs.map((x) => ((x + 40000) & 65535) >> (x & 15)), few.map((x) => 200 >> (x & 7))].map(show).join('; ')]
})
cell('moved further', () => {
  odd = 0
  const ys = Uint32Array.from({ length: 64 + upto(80) }, () => upto(1024)), ks = ys.map(() => upto(9)), x = Uint8Array.from({ length: 16 }, () => upto(10)), y = Uint8Array.of(upto(256)), out = new Uint8Array(16)
  const by = [144, 118, 4, 3, 252, 7, 2, 1, 217, 16, 161, 3, 127, 15, 160, 2], left = (v, k) => k > 7 ? 0 : v << k & 255
  S.moved_back(x, y, out)
  return [`${S.moved_parts(ys, ks)}; ${show(out)}`, `${ys.reduce((n, v, i) => n + ((v & 255) >> (ks[i] & 7) & 3), 0)}; ${show(x.map((v, i) => left(1, v) <= left(y[0], by[i]) ? 255 : 0))}`]
})
cell('moved from the top, and nothing over nothing', () => {
  odd = 0
  const x = Uint8Array.from({ length: 16 }, () => upto(256)), y = Uint16Array.from({ length: 8 }, () => upto(3) ? 65535 - upto(16) : upto(65536)), out = new Uint8Array(16), wide = new Uint16Array(8)
  S.moved_top(x, y, out, wide)
  const some = (n) => Float64Array.from({ length: n }, () => upto(9)), xs = some(5), a = some(8), b = some(8), by = BigInt64Array.from({ length: 8 }, () => BigInt(upto(2))), q = new Float64Array(8)
  S.over_nothing(xs, a, b, by, q)
  const over = [0, 1, 2, 3, 4, 5, 6, 7].map((i) => i % 2 ? (by[i - 1] ? a : b)[i - 1] : (xs[i] ?? 0) / 0)
  return [`${show(out)} ${show(wide)} ${[...q]}`, `${show(x.map((v) => 1 << 7 - (v & 7)))} ${show(y.map((v) => 65535 - v > 15 ? 0 : 1 << 65535 - v))} ${over}`]
})
cell('a list that is only read, and a shift of 128 bits', () => {
  odd = 0
  const xs = Array.from({ length: upto(20) }, () => upto(1 << 30)), seats = Array.from({ length: upto(9) }, () => ({ row: upto(100), free: upto(2) === 1 })), k = upto(200), y = BigInt(upto(1 << 30)) << 34n | BigInt(upto(1 << 30))
  const sum = xs.reduce((a, b) => a + b >>> 0, 0), free = seats.reduce((n, s) => n + (s.free ? s.row : 0), 0)
  return [`${S.list_sum(xs)} ${S.list_sum(Uint32Array.from(xs))} ${S.seats_free(seats, Uint8Array.from(xs))} ${S.far_up(k, y)}`, `${sum} ${sum} ${free + xs.length} ${(1n << BigInt((k + 63) % 64)) * y >> 64n}`]
})
cell('lower', () => {
  odd = 0
  const zeros = () => Float64Array.from({ length: 40 }, () => one([0, -0, 0, -0, 1.5, -2])), x = zeros(), y = zeros(), a = new Float64Array(40), b = new Float64Array(2), wanted = x.map((v, i) => v <= y[i] ? v : y[i])
  S.lower(x, y, a), S.lower_lanes(x.slice(0, 2), y.slice(0, 2), b)
  const signs = (xs) => [...xs].map((v) => Object.is(v, -0) ? '-0' : `${v}`).join()
  return [`${signs(a)}; ${signs(b)}`, `${signs(wanted)}; ${signs(wanted.slice(0, 2))}`]
})
cell('joined', () => {
  odd = 0
  const x = Uint8Array.from({ length: 32 }, () => 1 + upto(200)), z = x.map((v) => v + 1)
  for (let k = upto(3); k--;) x[upto(32)] = 0
  for (let k = upto(4); k--;) z[upto(32)] = 0
  const wanted = `${x.every((v) => v)}, ${[...x].filter((v, i) => v < z[i]).length}`
  return [`${S.all_set(x.slice(0, 16), x.slice(16))}, ${S.how_many(x.slice(0, 16), x.slice(16), z)}`, wanted]
})

lines.push(failed ? `${failed} values were wrong` : 'all right')
globalThis.table = lines.join('\n')
if (node) { console.log(globalThis.table); process.exitCode = failed ? 1 : 0 }
globalThis.done?.(globalThis.table)
