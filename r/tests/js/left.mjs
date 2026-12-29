// Whatever ends a call early leaves nothing behind, and the next call works. 10,000 turns, each with stops, failures, wrong arguments, errors that
// go through a callback, results with lists in them, columns, and things to hold that are ended or only let go. The host counts what is left:
//
//     node --expose-gc left.mjs                                    says where the unused memory of the module begins, before and after
//     cargo test --offline --features shared --test table          counts the blocks of malloc, in one/js/bridge
import * as S from './kinds.mjs'

const node = typeof process === 'object'
function throws(f, name, text) {
  let e
  try { f() } catch (x) { e = x }
  if (!e || e.name !== name || !e.message.includes(text)) throw new Error(`expected ${name} ${text}, found ${e && `${e.name} ${e.message}`}`)
}
function same(got, want) { if (got !== want) throw new Error(`expected ${want}, found ${got}`) }
const person = (i) => ({ name: 'Ann ä', scores: [1, 2, i], rows: [{ id: i, price: 1, qty: 2, active: true }], tags: ['a', 'more than a few letters of text'], value: { is: 'At', p: { x: 1, y: 2 }, xs: [1, 2, 3] }, flags: [true, false] })

function turn(i) {
  const p = person(i), long = Float64Array.from({ length: 200 }, (_, k) => k)
  // It fails with a copy of a person already made, and it gives one.
  throws(() => S.or_person(p, 'Full', true), 'Fault', 'Full')
  same(S.or_person(p, 'Full', false).tags[1], p.tags[1])
  // The last of many things in an argument is wrong.
  throws(() => S.echo_Person({ ...p, flags: [true, 1] }), 'TypeError', 'x.flags[1]: expected true or false')
  throws(() => S.echo_list_Person([p, p, { ...p, tags: ['x', '\ud800'] }]), 'TypeError', 'x[2].tags[1]: this string has half of a letter in it')
  // JavaScript throws, or gives something wrong, while a list is being made of what it gives. And a call inside of a call that stops.
  throws(() => S.map(long, { done() {}, each(x, k) { if (k === 150) throw new RangeError('mine'); return x } }), 'RangeError', 'mine')
  throws(() => S.map(long, { done() {}, each: (x, k) => k === 150 ? 'x' : x }), 'TypeError', 'each: what it gave')
  same(S.map(long, { done() {}, each(x, k) { if (k === 100) throws(() => new S.Bag().at(3), 'Error', 'there is no such element'); return x + 1 } })[199], 200)
  // What is held: it stops, it fails, it is ended, it is only let go.
  const b = S.bag([1, 2, 3])
  b.put(i, 'a text that a bag keeps')
  same(b.all().length, 4)
  throws(() => b.at(9), 'Error', 'there is no such element')
  throws(() => b.put_and_stop(3), 'Error', 'stopped')      // it was half done, so this has ended
  throws(() => b.all(), 'TypeError', 'this Bag has ended')
  const c = new S.Bag()
  throws(() => c.take(), 'Fault', 'Missing')
  c.put(1, 'x')
  c.end(), c.end()
  const d = S.bag([1, 2, 3]), e = new S.Bag()
  d.put(1, 'and nobody ends this one'), d.pour(e)
  // Columns, ours and of anybody.
  const rows = S.Row.columns(100)
  rows.id.fill(i)
  same(S.by_field(rows)[99].id, i)
  S.half_rows(rows, 100)
  S.memory.free(rows)
  const xs = S.memory.array(Float64Array, 50)
  S.turn_f64(xs)
  S.memory.free(xs)
  const other = S.memory.array(Float64Array, 50)            // it may get the same place
  other.fill(3)
  throws(() => S.turn_f64(xs), 'TypeError', 'memory.free has given this typed array back')
  same(other[0], 3)
  const mine = S.memory.array(Float64Array, 50)             // a getter gives it back while the call is on its way
  let next
  throws(() => S.beside(mine, { get x() { S.memory.free(mine), next = S.memory.array(Float64Array, 50), next.fill(4); return 1 }, y: 2 }), 'TypeError', 'memory.free was called while')
  same(next[0], 4)
  same(S.beside(next, { x: 1, y: 2 }), 1)
  same(next[0], 7)
  const last = S.memory.array(Float64Array, 50)             // and so may one in an ordinary array
  throws(() => S.add_to(last, [1, { valueOf() { return 1 } }]), 'TypeError', 'expected')
  throws(() => S.add_to(last, Object.defineProperty([1, 2], 1, { get() { S.memory.free(last); return 1 } })), 'TypeError', 'memory.free was called while')
  S.memory.free(next)
  S.memory.free(other)
  // The same columns twice, and once so that only a look at the memory itself shows it.
  const two = S.Row.columns(2), names = Object.keys(two)
  throws(() => S.rows_to(two, two), 'TypeError', 'is the same memory as')
  throws(() => S.rows_to(two, Object.create(Object.fromEntries(names.map((n) => [n, two[n]])))), 'TypeError', 'is the same memory as')
  let first = true
  throws(() => S.rows_to(two, Object.defineProperty({ ...two }, 'id', { enumerable: true, get() { const was = first; first = false; return was ? two.id : new Uint32Array(2) } })), 'TypeError', 'is the same memory as')
  S.memory.free(two)
  // With functions of JavaScript in the middle all is copied. What was given back before, or meanwhile, is still nobody's.
  const js = { each: (x) => x + 1, done() {} }, back = 'memory.free has given this typed array back'
  const old = S.memory.array(Float64Array, 4), old3 = S.memory.array(BigUint64Array, 3), rows4 = S.Row.columns(4)
  S.map_in_place(old, js), S.rows_wait(rows4, js), S.echo_u64_3(old3)
  same(old[0], 1)
  S.memory.free(old), S.memory.free(old3), S.memory.free(rows4)
  const live = S.memory.array(Float64Array, 4), live2 = S.Row.columns(4)
  for (const f of [S.map_in_place, S.map]) throws(() => f(old, js), 'TypeError', back)
  throws(() => S.echo_u64_3(old3), 'TypeError', back)
  throws(() => S.rows_wait(rows4, js), 'TypeError', 'these columns were given back')
  throws(() => S.map_in_place(live, { each(x, i) { if (i === 3) S.memory.free(live); return 5 } }), 'TypeError', back)
  throws(() => S.rows_wait(live2, { done() { S.memory.free(live2) } }), 'TypeError', back)
}
export function turns(n) { for (let i = 0; i < n; i++) turn(i) }
globalThis.turns = turns

if (node) {
  // A block of a size that nobody else asks for lies where the memory was not used before.
  const rest = () => new Promise((done) => setTimeout(done, 20))
  const settle = async () => { for (let i = 0; i < 5; i++) gc(), await rest() }
  const end = (n) => { const xs = S.memory.array(Uint8Array, n); const at = xs.byteOffset; S.memory.free(xs); return at }
  const some = async (n) => { for (let i = 0; i < n; i++) turns(1000), await settle() }      // always as many in between, because what is only let go piles up until then
  await some(2)
  const before = end(1 << 22), heap = process.memoryUsage().heapUsed
  await some(10)
  const after = end(1 << 23), more = after - before - (1 << 23)      // with its head a block takes the next power of two
  console.log(`after 10,000 turns ${more - 16} bytes more in the module, and ${((process.memoryUsage().heapUsed - heap) / 1024).toFixed()} KB more in Node`)
  if (more !== 16) process.exit(1)
}
