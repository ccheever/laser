// What the race asks for, the same in Ibex and in Node: each entry is a call that is made so many times. Beside each copy of the library lies a copy
// of this, which imports from it by name as every program does.
import { Bag, Row, ask_100, divide, letters, may_fail, memory, rows_of, scale, squares_of, total, total_wrapped } from './rows.mjs'

export function work() {
  const rows = (n) => Array.from({ length: n }, (_, i) => ({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 }))
  const columns = (n) => {
    const c = Row.columns(n)
    rows(n).forEach((r, i) => { c.id[i] = r.id, c.price[i] = r.price, c.qty[i] = r.qty, c.active[i] = r.active })
    return c
  }
  const loop = (rows) => { let sum = 0; for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.price * r.qty } return sum }
  const by_columns = ({ price, qty, active }) => { let sum = 0; for (let i = 0; i < price.length; i++) if (active[i]) sum += price[i] * qty[i]; return sum }
  const large = memory.array(Float32Array, 1000000).fill(1.5), own = new Float32Array(1000000).fill(1.5), ten = rows(10), thousand = rows(1000), c = columns(1000), c10 = columns(10), b = new Bag()
  const outside = { id: c.id.slice(), price: c.price.slice(), qty: c.qty.slice(), active: c.active.slice() }
  const by = 1.0000001
  let n = 0
  b.put(1)
  return {
    large, c,
    scale: () => scale(large, by), scale_own: () => scale(own, by), scale_js: () => { const xs = large, f = Math.fround(by); for (let i = 0; i < xs.length; i++) xs[i] = xs[i] * f },
    total_c: () => total(c), wrapped: () => total_wrapped(c), total_outside: () => total(outside), total_c10: () => total(c10), total_1000: () => total(thousand), total_10: () => total(ten), total_0: () => total([]),
    loop_1000: () => loop(thousand), loop_10: () => loop(ten), loop_c: () => by_columns(c),
    two: () => divide(7, 2), two_js: () => Math.floor(7 / 2),
    take: () => b.take(0),
    text: () => letters('a text of forty letters, or so it seems.'),
    text_js: () => 'a text of forty letters, or so it seems.'.length,
    ask: () => ask_100({ next: (x) => x + 1 }),
    squares: () => squares_of(1000), squares_js: () => { const xs = new Float64Array(1000); for (let i = 0; i < 1000; i++) xs[i] = i * i; return xs },
    made: () => rows_of(100), made_js: () => { const out = []; for (let i = 0; i < 100; i++) out.push({ id: i, price: i, qty: i, active: true }); return out },
    fault: () => { try { may_fail(0) } catch (e) { n++ } }, fault_js: () => { try { throw new Error('Missing') } catch (e) { n++ } },
    held: () => { new Bag().end() },
  }
}
export function go(f, times) { let x; for (let i = 0; i < times; i++) x = f(); return x }
