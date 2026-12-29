// Lists that are nearly right. Each comes from its number alone, so whatever goes wrong can be had again.
let seed = 0, ran = 0
function start(n) { seed = (n * 2654435761 + 1013904223) >>> 0; for (let i = 0; i < 3; i++) next() }
function next() { seed ^= seed << 13; seed ^= seed >>> 17; seed ^= seed << 5; return seed >>> 0 }
function any(n) { return next() % n }
function one(xs) { return xs[any(xs.length)] }
function ran_so_far() { return ran }

const bits = new DataView(new ArrayBuffer(8))
function odd_nan() { bits.setUint32(0, 0x7ff00000 | (any(2) << 31) | next() >>> 12); bits.setUint32(4, next() | 1); return bits.getFloat64(0) }
const edges = [0, -0, 1, -1, 7, 127, 128, -128, -129, 255, 256, 32767, 32768, -32768, -32769, 65535, 65536, 16777216, 16777217, 268435455, 268435456, -268435456, -268435457,
  2147483647, 2147483648, -2147483648, -2147483649, 4294967295, 4294967296, 9007199254740991, 9007199254740992, 1.5, -2.5, 0.1, 0.5, 1e-320, 1e300, NaN, Infinity, -Infinity]
// A whole number may be written as one or as a float, and `edges` has only floats in it, so half of these are made whole again.
function odd_number() { const k = any(8), x = k === 0 ? odd_nan() : k === 1 ? next() / 16 : k === 2 ? next() : k === 3 ? -any(1 << 30) : one(edges); return any(2) && Object.is(x | 0, x) ? x | 0 : x }
function odd_thing() {
  switch (any(22)) {
    case 17: return { a: { b: { c: 1n } } }
    case 18: return [[[1, 'x'], [Symbol()]]]
    case 19: { const a = [1]; a.push({ up: a }); return a }
    case 20: return Object.defineProperty({ a: 1 }, 'b', any(2) ? { get() { ran++; return 1n }, enumerable: true } : { value: 1n })
    case 21: { let a = [any(2) ? 1 : () => 1]; for (let i = any(70); i--;) a = any(2) ? [a] : { a }; return a }
    case 0: return undefined
    case 1: return null
    case 2: return String(any(100))
    case 3: return ''
    case 4: return true
    case 5: return false
    case 6: return BigInt(any(100))
    case 7: return Symbol('s')
    case 8: return () => 1
    case 9: return {}
    case 10: return [1, 2]
    case 11: return new Uint8Array(3)
    case 12: return new Map()
    case 13: { const a = { deep: [{}] }; a.deep[0].self = a; return a }
    case 14: return { a: { b: [1, 'é', null] }, c: undefined }
    case 15: return new Proxy({ x: 1 }, traps)
    default: return new Date(0)
  }
}
// Every way into a proxy counts, as every getter does.
const traps = new Proxy({}, { get() { ran++; return undefined } })

const id = () => any(3) ? any(1000) : 268435456 + any(4000000000 - 268435456)
function row() { return { id: id(), price: any(4) ? any(2000) : id(), qty: any(5) ? any(50) : any(1 << 20), active: any(3) > 0 } }
// Half of these have only numbers that lie in the object itself. The bridge looks twice at an object where one lies elsewhere, and what the first
// look lets through by mistake is seen only where there is no second one.
function money() {
  if (any(2)) return { at: any(1000), rate: any(100), kind: any(256), step: any(65536) - 32768, low: any(256) - 128, high: any(65536), left: any(1 << 20) - 500000, on: any(2) > 0 }
  return { at: any(3) ? next() / 1024 : any(1000), rate: any(2) ? any(1000) / 8 : any(100), kind: any(256), step: any(65536) - 32768, low: any(256) - 128, high: any(65536), left: (next() | 0), on: any(2) > 0 }
}
function outer() { return { id: BigInt(any(1000)), inner: { a: any(65536), b: any(65536) }, x: next() / 64, back: BigInt(any(1000)) - 500n } }

// The same fields, but the object is made in another way.
function made_otherwise(r) {
  const names = Object.keys(r), first = names[0]
  switch (any(14)) {
    case 12: { const o = {}, n = one(names); for (const k of names) if (k === n) Object.defineProperty(o, k, { value: r[k], enumerable: false, writable: true, configurable: true }); else o[k] = r[k]; return o }
    case 13: { const o = {}, n = one(names); for (const k of names) if (k === n) Object.defineProperty(o, k, { get() { ran++; return r[k] }, enumerable: true }); else o[k] = r[k]; return o }
    case 0: { const o = {}; for (const n of names.reverse()) o[n] = r[n]; return o }
    case 1: { const o = {}; for (const n of names) o[n] = r[n]; return o }
    case 2: return Object.freeze(r)
    case 3: return Object.seal(r)
    case 4: return Object.assign(Object.create(null), r)
    case 5: return Object.assign(Object.create({ [first]: 5, more: 1 }), r)
    case 6: { class Thing { constructor() { Object.assign(this, r) } get twice() { ran++; return 2 } }; return new Thing() }
    case 7: { const o = {}; for (let i = 0; i < 300; i++) o['x' + i] = i; for (const n of names) o[n] = r[n]; return o }
    case 8: { const o = {}; for (let i = 0; i < 300; i++) o['x' + i] = i; for (const n of names) o[n] = r[n]; for (let i = 0; i < 300; i++) delete o['x' + i]; return o }
    case 9: { const o = {}; for (let i = 0; i < 9; i++) o['x' + i] = i; for (const n of names) o[n] = r[n]; return o }
    case 10: return JSON.parse(JSON.stringify(r, (k, v) => typeof v === 'bigint' ? Number(v) : v))
    default: { const o = { ...r }; o[Symbol('own')] = 1; return o }
  }
}
// One field that is not as it should be, or that somebody might not see.
function spoiled(r) {
  const names = Object.keys(r), n = one(names)
  switch (any(16)) {
    case 0: case 1: case 2: case 14: case 15: r[n] = odd_number(); return r
    case 3: r[n] = odd_thing(); return r
    case 4: delete r[n]; return r
    case 5: { const v = r[n]; delete r[n]; r[n] = v; return r }
    case 6: Object.defineProperty(r, n, { get() { ran++; return 1 }, enumerable: any(2) > 0 }); return r
    case 7: Object.defineProperty(r, n, { value: r[n], enumerable: false }); return r
    case 8: r.more = odd_thing(); return r
    case 9: r.more = odd_number(); return r
    case 10: Object.defineProperty(r, 'more', { get() { ran++; return Symbol() }, enumerable: any(2) > 0 }); return r
    case 11: Object.defineProperty(r, 'more', { value: Symbol(), enumerable: false }); return r
    case 12: { const o = Object.create(r); for (const k of names) if (k !== n) o[k] = r[k]; return o }
    default: { const o = {}; for (const k of names) if (k !== n) o[k] = r[k]; Object.defineProperty(o, n, { set(v) { ran++ }, enumerable: true }); return o }
  }
}
function no_row(make) {
  switch (any(8)) {
    case 0: return new Proxy(make(), traps)
    case 1: return Object.values(make())
    case 2: return [...Object.values(make()), 9]
    case 3: return Object.values(make()).slice(1)
    case 4: return odd_number()
    default: return odd_thing()
  }
}
function spoiled_list(xs, make) {
  const n = xs.length, i = n ? any(n) : 0
  switch (any(14)) {
    case 0: delete xs[i]; return xs
    case 1: xs[n + 1 + any(4)] = make(); return xs
    case 2: xs.length = n + 1; return xs
    case 3: xs[n + 5000] = make(); return any(20) ? xs.slice(0, n) : xs
    case 4: xs.name = 'x'; return xs
    case 5: return Object.freeze(xs)
    case 6: return new Proxy(xs, traps)
    case 7: { class List extends Array {}; return List.from(xs) }
    case 8: { const o = { length: n }; for (let k = 0; k < n; k++) o[k] = xs[k]; return o }
    case 9: return (function () { return arguments })(...xs)
    case 10: { const o = new Array(n); for (let k = n; k--;) o[k] = xs[k]; return o }
    case 11: Object.defineProperty(xs, i, { get() { ran++; return make() }, enumerable: true, configurable: true }); return xs
    case 12: return new Set(xs)
    default: return any(3) ? xs : odd_thing()
  }
}
// All objects have a field that nobody asked for, so they are of one shape, and perhaps one of these fields holds something that is no data.
function all_have_more(xs) {
  const bad = any(3) ? any(xs.length || 1) : -1
  const more = (i) => i === bad ? any(2) ? odd_thing() : { a: [1, { b: odd_thing() }] } : one([1, 'text', null, undefined, { a: [1, 'x'], b: { c: true } }, [1.5, 2], []])
  if (any(4)) return xs.map((r, i) => ({ ...r, more: more(i) }))
  xs.forEach((r, i) => { r.more = more(i) })                // Ibex may keep this one outside of the object
  return xs
}
function list_of(make, n) { const xs = []; for (let i = 0; i < n; i++) xs.push(make()); return xs }
function odd_list(make) {
  const xs = list_of(make, any(6) ? any(12) : any(8) ? 0 : 100 + any(300)), how = any(12)      // the bridge writes 128 at a time
  if (how < 3) return xs                                    // nothing is wrong with these
  if (how < 5) return xs.map(r => any(3) ? r : made_otherwise(r))
  if (how === 5) { const like = any(50); return xs.map(r => { const s = seed; seed = like + 77; for (let k = 0; k < 3; k++) next(); const o = made_otherwise(r); seed = s; return o }) }
  if (how > 9) return all_have_more(xs)
  if (xs.length === 0 || how === 6) return spoiled_list(xs, make)
  const i = any(xs.length)
  xs[i] = any(4) ? spoiled(xs[i]) : no_row(make)
  if (how === 9) xs[any(xs.length)] = xs[any(xs.length)]
  return xs
}
function odd_rows(n) { start(n); return odd_list(row) }
function odd_money(n) { start(n); return odd_list(money) }
function odd_outers(n) { start(n); return odd_list(outer) }
function odd_row(n) { start(n); const r = row(); return any(3) ? any(2) ? made_otherwise(r) : spoiled(r) : any(3) ? r : no_row(row) }
function odd_outer(n) { start(n); const r = outer(); return any(3) ? any(2) ? made_otherwise(r) : spoiled(r) : any(3) ? r : no_row(outer) }

const kinds = { u8: Uint8Array, i8: Int8Array, u16: Uint16Array, i16: Int16Array, u32: Uint32Array, i32: Int32Array, f32: Float32Array, f64: Float64Array, u64: BigUint64Array, i64: BigInt64Array }
function odd_text() { return one(['', 'plain', 'a longer text of plain letters, too long to be short', 'é', 'ÿ', '\u{1f600} and more', '\ud800 alone', 'x'.repeat(any(300)), 'a long text to cut a piece from'.slice(2, 2 + any(28)), 'zero\0byte', 'é long enough for two bytes ' + 'x'.repeat(40)]) }
// What a function takes that wants numbers of this kind: a typed array, a list that is written out, or something else.
function odd_numbers(n, kind) {
  start(n)
  const names = Object.keys(kinds), wide = kind[1] === '6' && kind[0] !== 'f', T = kinds[any(8) ? kind : one(names)] ?? Uint8Array
  const big = T === BigUint64Array || T === BigInt64Array, size = T.BYTES_PER_ELEMENT, count = any(5) ? any(40) : 0
  const fill = (ta) => { const all = new Uint8Array(ta.buffer, ta.byteOffset, ta.byteLength); for (let i = 0; i < all.length; i++) all[i] = any(4) ? next() : any(2) ? 255 : 0; return ta }
  switch (any(16)) {
    case 0: case 1: return fill(new T(count))
    case 2: { const from = any(4), b = new ArrayBuffer((count + from + 2) * size); fill(new Uint8Array(b)); return new T(b, from * size, count) }
    case 3: return fill(new T(count + 3)).subarray(1 + any(2), 1 + count)
    case 4: { const b = new ArrayBuffer(count * size, { maxByteLength: (count + 9) * size }), t = fill(any(2) ? new T(b) : new T(b, 0, count)); if (any(2)) b.resize(any(count + 9) * size); return t }
    case 5: { const b = new SharedArrayBuffer(count * size); return fill(new T(b)) }
    case 6: return Object.assign(fill(new T(count)), { more: 1 })
    case 7: return one([new DataView(new ArrayBuffer(8)), new ArrayBuffer(8), new Uint8ClampedArray(4), { length: 0 }, null, undefined, 5, 'text', odd_thing()])
    case 8: return odd_text()
    default: {
      const xs = [], T = kinds[kind], how = any(6), v = T ? fill(new T(1)) : [true]
      for (let i = 0; i < count; i++) xs.push(kind === 'bool' ? any(2) > 0 : wide || how < 3 ? (T ? fill(v)[0] : any(2)) : how === 3 ? any(100) : any(100) / 4)
      if (how === 2 && kind !== 'bool' && !wide) for (let i = 0; i < count; i++) if (!(xs[i] === xs[i])) xs[i] = 0
      if (count && !any(3)) xs[any(count)] = any(3) ? odd_thing() : odd_number()
      if (count && !any(6)) delete xs[any(count)]
      if (any(3)) return any(8) ? xs : Object.freeze(xs)
      const o = new Array(count)                            // Ibex keeps this one as words, and one with only numbers from the start as floats
      for (let i = 0; i < count; i++) if (i in xs) o[i] = xs[i]
      return o
    }
  }
}
function odd_word(n) { start(n); return any(8) ? any(6) ? odd_number() : one([0n, 1n, -1n, 255n, 18446744073709551615n, 18446744073709551616n, 9223372036854775807n, -9223372036854775808n, -9223372036854775809n, 1n << 200n, -(1n << 99n)]) : odd_thing() }

// What the functions for lists of numbers should give for a typed array, worked out here.
function should_sum(xs) {
  if (!ArrayBuffer.isView(xs)) return undefined
  const big = !(xs instanceof Float32Array || xs instanceof Float64Array)
  let sum = big ? 0n : 0
  for (const x of xs) sum += big ? BigInt(x) : x
  return sum
}
const right = { sum_u8: Uint8Array, sum_i8: Int8Array, sum_u16: Uint16Array, sum_i16: Int16Array, sum_u32: Uint32Array, sum_i32: Int32Array, sum_f32: Float32Array, sum_f64: Float64Array, sum_u64: BigUint64Array, sum_i64: BigInt64Array }
function is_right(name, xs) { return right[name] !== undefined && Object.getPrototypeOf(xs ?? 0) === right[name].prototype }
function is_gone(xs) { try { for (const x of xs) break; return false } catch (e) { return true } }
function all_kinds() { return kinds }
function list_of_rows(n) { const xs = []; for (let i = 0; i < n; i++) xs.push({ id: i, price: i % 997, qty: i, active: true }); return xs }
