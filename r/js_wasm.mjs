// The part of a module for Node, Bun and browsers that is the same in all of them. `js_glue.py` puts it in front of the functions that it
// writes, inside of one function, so no name of a program can meet a name in here. LLP 0068.012 has the rules.
const { getOwnPropertyDescriptor: own, getPrototypeOf, is, defineProperty } = Object, { isArray } = Array, { isInteger } = Number, { fround } = Math
const Typed = getPrototypeOf(Uint8Array.prototype)
const getter = (name) => Function.prototype.call.bind(own(Typed, name).get)            // as they are now, because an object may have others under these names
const tagOf = getter(Symbol.toStringTag), bufferOf = getter('buffer'), startOf = getter('byteOffset'), lengthOf = getter('length')
const loopOver = Function.prototype.call.bind(Typed.values), setAll = Function.prototype.call.bind(Typed.set), KINDS = { Uint8Array, Uint16Array, Uint32Array, BigUint64Array, Int8Array, Int16Array, Int32Array, BigInt64Array, Float32Array, Float64Array }

// What is wrong with an argument, and where in it.
class No { constructor(what, path) { this.what = what, this.path = path } }
class Stop { constructor(code) { this.code = code } }
const no = (v, wanted, path = '') => { throw new No(`expected ${wanted}, found ${named(v)}${old(v)}`, path) }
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
let dv, u8, past = null                                     // `past` has the buffers of this memory from before it grew
/** After whatever may have made the memory larger, because then JavaScript takes all views of it away. */
function look() {
  if (dv?.buffer === heap.buffer) return
  if (dv) (past ??= new WeakSet()).add(dv.buffer)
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
let low = 0, end = 0, N = 0, P = 0                          // more results: N is how many there are, and P where they lay in this memory, or -1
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
const old = (v) => past !== null && kindOf(v) && past.has(bufferOf(v)) ? '. It shows the memory of this module as it was before it grew, so make it anew, from what memory.renew gives' : ''
function gone(v) { try { loopOver(v) } catch { throw new No('the memory of this typed array is gone, or shorter than it was' + old(v), '') } }
/** An array of ours that lost its elements when this memory grew, which the arguments of this very call may have done: the one that shows them now. Whoever asks a typed array where it lies, or how long it
    is, asks this one. */
function still(v) {
  const k = past !== null && arrays.get(v)
  return k?.at ? shown(k) : v
}
function copied(v, kind, size, wanted) {
  if (kindOf(v) !== kind) no(v, wanted)
  v = still(v)
  const n = lengthOf(v), from = bufferOf(v) === heap.buffer ? startOf(v) : -1
  if (!n) gone(v)
  const at = room(n * size)                                 // if this makes the memory grow, `v` is empty
  from < 0 ? setAll(new KINDS[kind](heap.buffer, at, n), v) : u8.copyWithin(at, from, from + n * size)
  N = n, P = from
  return at
}
/** One that may be changed has to be a typed array, and nobody else may write to it at the same time. */
function lent(v, kind, wanted) {
  if (kindOf(v) !== kind) no(v, wanted)
  if (SHARED && bufferOf(v) instanceof SHARED) throw new No('this memory is shared, so somebody else could write to it at the same time', '')
}
const SHARED = globalThis.SharedArrayBuffer
let late = null                                             // what one of them had, while the others get theirs
/** What was lent for a change gets it. Did it lie in this memory? Then its place is known, also if the memory has grown since, as long as nobody has given something back. */
function back(v, kind, at, n, place, gave_) {
  try {
    if (place >= 0 && gave === gave_) return void u8.copyWithin(place, at, at + n * KINDS[kind].BYTES_PER_ELEMENT)
    v = still(v)
    if (kindOf(v) !== kind || lengthOf(v) !== n) throw new TypeError('an array that was lent for a change has lost its memory, or has another length now')
    setAll(v, new KINDS[kind](heap.buffer, at, n))
  } catch (e) { late ??= e }
}
function backs() { if (late !== null) { const e = late; late = null; throw e } }
/** Where argument `i` lies when it is read: its name, if it may change, the array, its memory, and from where to where. Later a getter may make that memory shorter, or the one of the module
    may grow, and then nobody can see where it was. */
function lies(all, i, name, v, edit) {
  const K = KINDS[kindOf(v)]
  if (K) {
    v = still(v)
    const buffer = bufferOf(v), from = startOf(v)
    all.push(i, name, edit, v, buffer === heap.buffer ? heap : buffer, from, from + lengthOf(v) * K.BYTES_PER_ELEMENT)
  } else if (tableIn(v)) tableSpots(v, (one, at, size) => all.push(i, `${name}.${one}`, edit, null, heap, at, at + size))
  else if (isColumns(v)) for (const one of Object.keys(v)) lies(all, i, `${name}.${one}`, v[one], edit)
}
const endOf = (x) => startOf(x) + lengthOf(x) * KINDS[tagOf(x)].BYTES_PER_ELEMENT
/** Was one of these the same memory as another when they were read, or is it now, and may it change? */
function apart(all) {
  for (let x = 7; x < all.length; x += 7) for (let y = 0; y < x; y += 7) {
    if (all[x + 4] !== all[y + 4] || !all[x + 2] && !all[y + 2]) continue
    const now = all[x + 4] !== heap, a = all[x + 3], b = all[y + 3]
    if (all[x + 5] < all[y + 6] && all[y + 5] < all[x + 6] || now && startOf(a) < endOf(b) && startOf(b) < endOf(a)) {
      const [one, two] = all[x] < all[y] ? [y, x] : [x, y]
      throw new No(`${all[one + 1]} is the same memory as ${all[two + 1]}, and one of them may change`, null)
    }
  }
}
/** Columns of ours that are used where they lie, as `kind` says, or the arrays that stand in them now. Only here is it decided which, so all that comes later looks at the same ones. */
function columnsOf(v, names, kind) {
  if (!isColumns(v) || tableIn(v) && tableAt(v, kind) >= 0) return v
  const once = {}
  for (const name of names) defineProperty(once, name, { value: v[name], enumerable: true })
  return once
}
function many(v, n, size) {
  if (n * size > 1 << 26) for (let i = 0; i < n; i++) if (!(i in v)) no(undefined, 'something in each place', `[${i}]`)      // one with holes may say that it is longer than any memory
  return room(n * size)
}
/** What lies in this memory already is looked at when all arguments are there: until then a getter of another one could write to it. */
function bools(at, n) { const i = wasm.js_odd(at, n) >>> 0; if (i < n) no(u8[at + i], '0 or 1', `[${i}]`) }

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
  #at = 0; #n = 0; #kind; #fields; #seen = new WeakRef(this)
  constructor(kind, fields, n) {
    if (!isInteger(n) || n < 0 || n > 0x7fffffff) throw new RangeError(`${kind}.columns: expected how many rows there are, found ${named(n)}`)
    let size = fields.length * 4 + 15 & -16
    const starts = fields.map(([, T]) => { const at = size; size += n * T.BYTES_PER_ELEMENT + 15; size -= size % 16; return at })
    this.#at = kept(size), this.#n = n, this.#kind = kind
    u8.fill(0, this.#at, this.#at + size)
    this.#fields = fields.map(([name, T], i) => [name, { at: this.#at + starts[i], n, T, column: true }])
    fields.forEach((_, i) => dv.setUint32(this.#at + 4 * i, this.#at + starts[i], true))
    anew(this)
    tables.add(this.#seen)
  }
  static {
    anew = (v) => { if (v.#at) for (const [name, k] of v.#fields) defineProperty(v, name, { value: shown(k), enumerable: true, configurable: true }) }
    tableIn = (v) => typeof v === 'object' && v !== null && #at in v
    tableAt = (v, kind) => {
      if (!(#at in v)) return -1
      if (!v.#at) throw new No('these columns were given back', '')
      if (v.#kind !== kind) return -1
      N = v.#n
      return v.#at
    }
    tableSpots = (v, each) => { for (const [name, { at, n, T }] of v.#fields) each(name, at, at && n * T.BYTES_PER_ELEMENT) }
    tableFree = (v) => {
      gave++
      if (!(#at in v)) return false
      if (v.#at) wasm.js_drop(v.#at)
      v.#at = 0, tables.delete(v.#seen)
      for (const [name, k] of v.#fields) {
        k.at = 0, (freed ??= new WeakSet()).add(k.now)      // the one that was made here, whatever stands under this name by now
        defineProperty(v, name, { value: new k.T(0), enumerable: true, configurable: true })
      }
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
  wasm.__stack_pointer.value = sp
  let deep = ''                                             // what comes back to itself, and was called last
  try { wasm.js_deep() } catch (x) { if (x instanceof Stop) deep = place(x.code) }
  wasm.js_over(mark)                                        // a function that stops leaves its lists behind
  stale = false
  look()
  if (e === thrown) return thrown = MADE, e
  if (e instanceof Stop) return new Error(`stopped: ${place(e.code)}`)
  if (e instanceof WebAssembly.RuntimeError && e.message.includes('nreachable'))      // see wasm_stack.py. It may be large arrays or too many calls
    return new Error(`stopped: ${what} and what it calls keep more than the 8 MB that the stack has${deep && `. Of all that comes back to itself, this was called last, and it may be over by now: ${deep.slice(deep.indexOf(', ') + 2)}`}`)
  return deep && (e instanceof RangeError || e instanceof WebAssembly.RuntimeError || e?.name === 'InternalError') ? new Error(`stopped: ${deep}`) : e      // the engine says that its stack is full
}
function place(code) { return `${WHY[code >>> 24]}, ${FILES[code >>> 16 & 255]}:${code - (FIRST[code >>> 16 & 255] << 16) & 0xffffff}` }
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
    const at = kept(n * T.BYTES_PER_ELEMENT)
    u8.fill(0, at, at + n * T.BYTES_PER_ELEMENT)
    return shown({ at, n, T })
  },
  renew: (xs) => shown(known(xs, 'renew')),
  free(xs) {
    gave++
    if (typeof xs === 'object' && xs !== null && tableFree(xs)) return
    const k = known(xs, 'free')
    wasm.js_drop(k.at)
    k.at = 0, (freed ??= new WeakSet()).add(xs).add(k.now)
  },
}
/** The array that shows this place now. The ones before it know the place as well, but they have lost their memory. */
function shown(k) {
  if (!k.now || bufferOf(k.now) !== heap.buffer) arrays.set(k.now = new k.T(heap.buffer, k.at, k.n), k)
  return k.now
}
function known(xs, what) {
  const k = arrays.get(xs)
  if (!k?.at || k.column && what === 'free') throw new TypeError(`memory.${what}: this is no array from memory.array, or it is given back already`)
  return k
}
