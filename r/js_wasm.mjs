// The part of a module for Node, Bun and browsers that is the same in all of them. `js_glue.py` puts it in front of the functions that it
// writes, inside of one function, so no name of a program can meet a name in here. LLP 0068.012 has the rules.
const { getOwnPropertyDescriptor: own, getPrototypeOf, is, defineProperty } = Object, { isArray } = Array, { isInteger } = Number, { fround } = Math
const Typed = getPrototypeOf(Uint8Array.prototype)
const getter = (name) => Function.prototype.call.bind(own(Typed, name).get)            // as they are now, because an object may have others under these names
const tagOf = getter(Symbol.toStringTag), bufferOf = getter('buffer'), startOf = getter('byteOffset'), lengthOf = getter('length')
const loopOver = Function.prototype.call.bind(Typed.values), KINDS = { Uint8Array, Uint16Array, Uint32Array, BigUint64Array, Int8Array, Int16Array, Int32Array, BigInt64Array, Float32Array, Float64Array }

// What is wrong with an argument, and where in it.
class No { constructor(what, path) { this.what = what, this.path = path } }
class Stop { constructor(code) { this.code = code } }
const no = (v, wanted, path = '') => { throw new No(`expected ${wanted}, found ${named(v)}`, path) }
const within = (e, step) => { if (e instanceof No && e.path !== null) e.path = step + e.path; return e }
function named(v) {
  if (typeof v === 'number') return is(v, -0) ? '-0' : String(v)
  if (typeof v === 'bigint') return `${v}n`
  if (typeof v === 'string') return v.length > 40 ? 'a long string' : whole(v) ? `'${v}'` : 'a string with half of a letter in it'
  if (v === null || typeof v === 'undefined' || typeof v === 'boolean') return String(v)
  return kindOf(v) ?? (typeof v === 'object' ? isArray(v) ? 'an array' : 'an object' : `a ${typeof v}`)
}

// If this memory grew, all arrays in it would lose their elements. So it is large from the start: an engine reserves the addresses, and takes memory only
// for what is used. One that does not want to give so many gives fewer, and then it may have to grow.
let heap, wasm
for (let pages = 1 << 14, code = new WebAssembly.Module(bytes(CODE)); !wasm; pages >>= 1) {
  try {
    heap = new WebAssembly.Memory({ initial: pages, maximum: 65536 })
    wasm = new WebAssembly.Instance(code, { env: { memory: heap }, laser: { stop(code) { throw new Stop(code) }, rem: (a, b) => a % b, secret: () => crypto.getRandomValues(new BigUint64Array(1))[0] }, js: asked() }).exports
  } catch (e) { if (pages < 32) throw e }
}
const out = wasm.js_out.value, top = wasm.__stack_pointer.value
let dv, u8
/** After whatever may have made the memory larger, because then JavaScript takes all views of it away. */
function look() {
  if (dv?.buffer === heap.buffer) return
  dv = new DataView(heap.buffer), u8 = new Uint8Array(heap.buffer)
  for (const x of tables) { const t = x.deref(); if (t) anew(t); else tables.delete(x) }
}
function bytes(code) {
  if (Uint8Array.fromBase64) return Uint8Array.fromBase64(code)
  const s = atob(code), b = new Uint8Array(s.length)
  for (let i = 0; i < b.length; i++) b[i] = s.charCodeAt(i)
  return b
}

// Room for what goes into a call. Calls lie in each other if a getter or a function of JavaScript calls again, so this is a stack.
const ROOM = 1 << 16, tables = new Set(), large = []
let low = 0, end = 0, N = 0                                 // N is a second result: how many there are
look()
function kept(n) {
  const at = n < 0xffff0000 ? wasm.js_keep(n) >>> 0 : 0
  if (!at) throw new RangeError('there is no memory left for this')
  look()
  return at
}
function room(n) {
  if (n > ROOM >> 2) { const at = kept(n); large.push(at); return at }
  if (!end) low = kept(ROOM), end = low + ROOM, first = low
  if (low + n > end) { const at = kept(n); large.push(at); return at }
  const at = low
  low = (at + n + 15 & -16) >>> 0
  return at
}
let first = 0
function release(was, many) {
  while (large.length > many) wasm.js_drop(large.pop())
  low = was || first
}

// Lists of words.
/** What kind of typed array this is, or undefined. All that is handed over goes through here, so one whose memory was given back gets no further. */
function kindOf(v) {
  if (freed !== null && freed.has(v)) throw new TypeError('memory.free has given this typed array back')
  return tagOf(v)
}
/** Where a typed array begins that lies in this memory already, or -1. */
function here(v, kind) {
  return kindOf(v) === kind && bufferOf(v) === heap.buffer ? (N = lengthOf(v), startOf(v)) : -1
}
function gone(v) {
  try { loopOver(v) } catch {
    throw new No('the memory of this typed array is gone, or shorter than it was' + (arrays.has(v) ? '. The memory of the module has grown, so take what memory.renew gives for it' : ''), '')
  }
}
function copied(v, kind, size, wanted) {
  if (kindOf(v) !== kind) no(v, wanted)
  const n = lengthOf(v)
  if (!n) gone(v)
  const at = room(n * size)
  new KINDS[kind](heap.buffer, at, n).set(v)
  N = n
  return at
}
/** One that may be changed has to be a typed array, and nobody else may write to it at the same time. */
function lent(v, kind, wanted) {
  if (kindOf(v) !== kind) no(v, wanted)
  if (SHARED && bufferOf(v) instanceof SHARED) throw new No('this memory is shared, so somebody else could write to it at the same time', '')
}
const SHARED = globalThis.SharedArrayBuffer
function back(v, kind, at, n) {
  if (kindOf(v) !== kind || lengthOf(v) !== n) throw new TypeError('an array that was lent for a change has lost its memory, or has another length now')
  v.set(new KINDS[kind](heap.buffer, at, n))
}
/** Is one of these the same memory as another, and may it change? `L` has the name, the value, and if it may change. */
function apart(...L) {
  if (L.length === 3 && tableIn(L[1])) return                // columns of ours do not meet
  const all = []
  for (let i = 0; i < L.length; i += 3) {
    const v = L[i + 1], edit = L[i + 2], array = (name, x) => spot(all, name, edit, bufferOf(x), startOf(x), lengthOf(x) * KINDS[kindOf(x)].BYTES_PER_ELEMENT)
    if (KINDS[kindOf(v)]) array(L[i], v)
    else if (tableIn(v)) tableSpots(v, (name, at, size) => spot(all, `${L[i]}.${name}`, edit, heap.buffer, at, size))
    else if (isColumns(v)) for (const name of Object.keys(v)) if (KINDS[kindOf(v[name])]) array(`${L[i]}.${name}`, v[name])
  }
}
function columnsOf(v, names) {
  if (!isColumns(v) || tableIn(v)) return v
  const once = {}
  for (const name of names) defineProperty(once, name, { value: v[name], enumerable: true })
  return once
}
function spot(all, name, edit, buffer, from, size) {
  const x = { name, edit, buffer, from, to: from + size }
  for (const y of all) if ((edit || y.edit) && x.buffer === y.buffer && x.from < y.to && y.from < x.to) throw new No(`${name} is the same memory as ${y.name}, and one of them may change`, null)
  all.push(x)
}
function many(v, n, size) {
  if (n * size > 1 << 26) for (let i = 0; i < n; i++) if (!(i in v)) no(undefined, 'something in each place', `[${i}]`)      // one with holes may say that it is longer than any memory
  return room(n * size)
}
function bools(v, at, n) { const i = wasm.js_odd(at, n) >>> 0; if (i < n) no(u8[at + i], '0 or 1', `[${i}]`) }

// Texts. Most are short and have only letters of ASCII, and then a loop is faster than asking somebody else.
const whole = (s) => s.isWellFormed ? s.isWellFormed() : !/[\ud800-\udbff](?![\udc00-\udfff])|(?<![\ud800-\udbff])[\udc00-\udfff]/.test(s)
const encoder = new TextEncoder(), decoder = new TextDecoder('utf-8', { fatal: true, ignoreBOM: true })
function text(s) {
  if (typeof s !== 'string') no(s, 'a string')
  const n = s.length, at = room(n * 3)
  let i = 0
  if (n < 64) for (; i < n; i++) { const c = s.charCodeAt(i); if (c > 127) break; u8[at + i] = c }
  if (i === n) return N = n, at
  if (!whole(s)) throw new No('this string has half of a letter in it, which UTF-8 cannot say', '')
  N = encoder.encodeInto(s, u8.subarray(at, at + n * 3)).written
  return at
}
function string(at, n) {
  if (n < 24) {
    let s = ''
    for (let i = 0; i < n; i++) { const c = u8[at + i]; if (c > 127) { s = undefined; break } s += String.fromCharCode(c) }
    if (s !== undefined) return s
  }
  try { return decoder.decode(u8.subarray(at, at + n)) } catch { throw new No('a text here is not UTF-8, so JavaScript has no string for it', '') }
}

// What JavaScript holds. The object has the address, and nobody else can get at it.
let heldAt, heldUse, heldDone, heldEnd
const MADE = {}, net = globalThis.FinalizationRegistry && new FinalizationRegistry((at) => wasm.js_end(at))
class Held {
  #at = 0; #kind; #busy = 0
  constructor(kind, bytes, key, at) {
    this.#at = key === MADE ? at : wasm.js_new(bytes) >>> 0
    if (!this.#at) throw new RangeError('there is no memory left for this')
    this.#kind = kind
    look()
    net?.register(this, this.#at, this)
  }
  static {
    heldAt = (v, kind, edit) => {
      if (typeof v !== 'object' || v === null || !(#at in v) || v.#kind !== kind) no(v, `a ${kind}`)
      if (!v.#at) throw new No(`this ${kind} has ended`, '')
      if (v.#busy < 0 || edit && v.#busy) throw new No(`this ${kind} is in use: a function that was given it is still running`, '')
      return v.#at
    }
    heldUse = (v, edit) => { v.#busy = edit ? -1 : v.#busy + 1 }
    heldDone = (v, edit) => { v.#busy = edit ? 0 : v.#busy - 1 }
    heldEnd = (v) => { net?.unregister(v); const at = v.#at; v.#at = 0; if (at) wasm.js_end(at) }
  }
  end() {
    if (this.#busy) throw new TypeError(`end: this ${this.#kind} is in use: a function that was given it is still running`)
    heldEnd(this)
  }
}
if (Symbol.dispose) defineProperty(Held.prototype, Symbol.dispose, { value: Held.prototype.end, writable: true, configurable: true })

// Columns that lie in this memory: an object with one typed array for each field, and a table that says where they are.
let anew, tableIn, tableAt, tableFree, tableSpots
class Columns {
  #at = 0; #n = 0; #kind; #fields; #shown = []; #seen = new WeakRef(this)
  constructor(kind, fields, n) {
    if (!isInteger(n) || n < 0 || n > 0x7fffffff) throw new RangeError(`${kind}.columns: expected how many rows there are, found ${named(n)}`)
    let size = fields.length * 4 + 15 & -16
    const starts = fields.map(([, T]) => { const at = size; size += n * T.BYTES_PER_ELEMENT + 15; size -= size % 16; return at })
    this.#at = kept(size), this.#n = n, this.#kind = kind
    u8.fill(0, this.#at, this.#at + size)
    this.#fields = fields.map(([name, T], i) => [name, T, this.#at + starts[i]])
    fields.forEach((_, i) => dv.setUint32(this.#at + 4 * i, this.#at + starts[i], true))
    anew(this)
    tables.add(this.#seen)
  }
  static {
    anew = (v) => {
      if (!v.#at) return
      v.#shown = v.#fields.map(([name, T, at]) => {
        const xs = new T(heap.buffer, at, v.#n)
        defineProperty(v, name, { value: xs, enumerable: true, configurable: true })
        return xs
      })
    }
    tableIn = (v) => typeof v === 'object' && v !== null && #at in v
    tableAt = (v, kind) => {
      if (!(#at in v)) return -1
      if (!v.#at) throw new No('these columns were given back', '')
      if (v.#kind !== kind) return -1
      N = v.#n
      return v.#at
    }
    tableSpots = (v, each) => { for (const [name, T, at] of v.#fields) each(name, at, v.#at && v.#n * T.BYTES_PER_ELEMENT) }
    tableFree = (v) => {
      gave++
      if (!(#at in v)) return false
      if (v.#at) wasm.js_drop(v.#at)
      v.#at = 0, tables.delete(v.#seen)
      for (const xs of v.#shown) (freed ??= new WeakSet()).add(xs)      // the ones that were made here, whatever stands under these names by now
      v.#shown = []
      for (const [name, T] of v.#fields) defineProperty(v, name, { value: new T(0), enumerable: true, configurable: true })
      return true
    }
  }
}
if (Symbol.dispose) defineProperty(Columns.prototype, Symbol.dispose, { value() { tableFree(this) }, writable: true, configurable: true })
const isColumns = (v) => typeof v === 'object' && v !== null && !isArray(v) && kindOf(v) === undefined

// How a call ends that does not give anything. `now` is the argument that was looked at, or null when the function itself was running.
let thrown = MADE, stale = false                            // an error of JavaScript that goes through, and if a full stack has kept us from tidying up
function failed(e, what, now, sp, mark) {
  if (now !== null) return e instanceof No ? new TypeError(now === undefined || e.path === null ? `${what}: ${e.what}` : `${what}: ${now}${e.path}: ${e.what}`) : e
  stale = true
  wasm.__stack_pointer.value = sp, wasm.js_over(mark)       // a function that stops leaves its lists behind
  stale = false
  look()
  if (e === thrown) return thrown = MADE, e
  let code = e instanceof Stop ? e.code : 0
  if (!code && (e instanceof RangeError || e instanceof WebAssembly.RuntimeError || e?.name === 'InternalError')) try { wasm.js_deep() } catch (x) { if (x instanceof Stop) code = x.code }      // the engine says that its stack is full, and this where
  return code ? new Error(`stopped: ${WHY[code >>> 24]}, ${FILES[code >>> 16 & 255]}:${code - (FIRST[code >>> 16 & 255] << 16) & 0xffffff}`) : e
}
function mend() { stale = false, wasm.__stack_pointer.value = top, wasm.js_over(0) }
function fault(name, why) {
  const e = new Error(why)
  defineProperty(e, 'name', { value: name, writable: true, configurable: true })
  e.why = why
  return e
}

// Arrays that lie in this memory from the start, so a call needs no copy.
const arrays = new WeakMap()
let gave = 0                                                // how often something was given back
let freed = null                                            // the ones that are given back: nobody looks before there is one
const memory = {
  array(T, n) {
    if (!Object.values(KINDS).includes(T)) throw new TypeError('memory.array: the first argument is a kind of typed array, like Float64Array')
    if (!isInteger(n) || n < 0 || n > 0x7fffffff) throw new RangeError('memory.array: the second argument is how many elements it has')
    const at = kept(n * T.BYTES_PER_ELEMENT), xs = new T(heap.buffer, at, n)
    u8.fill(0, at, at + n * T.BYTES_PER_ELEMENT)
    arrays.set(xs, { at, n, T })
    return xs
  },
  renew(xs) {
    const k = known(xs, 'renew')
    if (bufferOf(xs) === heap.buffer) return xs
    const again = new k.T(heap.buffer, k.at, k.n)
    arrays.delete(xs), arrays.set(again, k)
    return again
  },
  free(xs) {
    gave++
    if (typeof xs === 'object' && xs !== null && tableFree(xs)) return
    wasm.js_drop(known(xs, 'free').at)
    arrays.delete(xs), (freed ??= new WeakSet()).add(xs)
  },
}
function known(xs, what) {
  return arrays.get(xs) ?? (() => { throw new TypeError(`memory.${what}: this is no array from memory.array, or it is given back already`) })()
}
