// What a browser may meet and Node does not: another engine. `node.mjs` starts this with the shell of JavaScriptCore, which every Mac has. It has no
// TextEncoder, so that is made up there.
import * as lib from './rows.mjs'
const { memory } = lib
let held = 0, wrong = 0
function same(got, want, what) { held++; if (got !== want) { wrong++; print(`WRONG ${what}: ${got}, and it should be ${want}`) } }
function told(f) { try { return f() } catch (e) { return `${e.name}: ${e.message}` } }
const rows = Array.from({ length: 1000 }, (_, i) => ({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 }))
same(lib.total(rows), 1979049, 'total')
same(lib.sum_u8('é'), 364n, 'a text')
same(JSON.stringify(lib.pick(rows, 5)), '{"id":5,"price":5,"qty":5,"active":true}', 'pick')
same(told(() => lib.w64(5)), 'TypeError: w64: x: expected a bigint from 0 to 2n ** 64n - 1n, found 5', 'a number is no bigint')
const xs = memory.array(Float64Array, 10)
xs.fill(1.5)
same(lib.sum_f64(xs), 15, 'an array in memory')
same(lib.squares(200000, 5), 2666646666700005, 'a list that needs more memory')
same(lib.sum_f64(memory.renew(xs)), 15, 'and after that')
let inner = 0
const sly = new Proxy(rows.slice(0, 300), { get(o, k) { inner += lib.total(rows.slice(0, 5)) + lib.divide(6, 3); return o[k] } })
same(lib.total(sly), lib.total(rows.slice(0, 300)), 'a trap that calls in')
same(inner > 0, true, 'the trap ran')
for (let i = 0; i < 10000; i++) {
  same(told(() => lib.squares(1000, 1000)).startsWith('Error: stopped: there is no such element'), true, 'a stop')
  if (i % 100 === 0) same(told(() => lib.endless(1)).startsWith('Error: stopped: does not end'), true, 'a full stack')
  same(lib.divide(i, 1), i, 'the next call')
}
print(`${held} checks in JavaScriptCore, ${wrong} wrong`)
