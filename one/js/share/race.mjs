// The race in Node: node race.mjs FOLDER THE_SAME_AGAIN PLAIN.wasm OUT.csv. In Ibex, `examples/share.rs` asks for `all` and `go`.
import { work, go } from './work.mjs'
const all = work()
globalThis.all = all, globalThis.go = go
if (typeof process === 'object') {
  const { readFileSync, writeFileSync } = await import('node:fs')
  const [, , , second, wasm, out] = process.argv
  const more = (await import(`${second}/work.mjs`)).work()
  const memory = new WebAssembly.Memory({ initial: 1 << 14, maximum: 65536 }), plain = new WebAssembly.Instance(new WebAssembly.Module(readFileSync(wasm)), { env: { memory } }).exports, at = plain.room.value
  new Float32Array(memory.buffer, at, 1000000).fill(1.5)
  const by = 1.0000001, there = {}
  let next = at + 4000000
  for (const k of ['price', 'qty', 'active']) { const T = all.c[k].constructor; there[k] = next, new T(memory.buffer, next, 1000).set(all.c[k]), next += 4000 }
  const copy = 'the second copy of Laser', csv = ['workload,way,round,calls,ns_per_call']
  const by_hand = { scale: () => plain.plain_scale(at, 1000000, by), total: () => plain.plain_total(there.price, there.qty, there.active, 1000), careful: () => plain.careful_total(there.price, there.qty, there.active, 1000), two: () => plain.plain_divide(7, 2) }
  const race = [
    ['a million floats changed in place', { Laser: all.scale, [copy]: more.scale, 'WebAssembly by hand': by_hand.scale, 'Laser with an array from outside': all.scale_own, JavaScript: all.scale_js }],
    ['total of 1000 rows in columns', { Laser: all.total_c, [copy]: more.total_c, 'WebAssembly by hand': by_hand.total, 'by hand and it looks if the sum fits': by_hand.careful, 'JavaScript over objects': all.loop_1000, 'JavaScript over columns': all.loop_c, 'Laser with columns from outside': all.total_outside }],
    ['the same where the sum may go round', { Laser: all.wrapped, [copy]: more.wrapped, 'WebAssembly by hand': by_hand.total }],
    ['total of 10 rows in columns', { Laser: all.total_c10, [copy]: more.total_c10, 'JavaScript over objects': all.loop_10 }],
    ['total of 1000 objects', { Laser: all.total_1000, [copy]: more.total_1000, JavaScript: all.loop_1000 }],
    ['total of 10 objects', { Laser: all.total_10, [copy]: more.total_10, JavaScript: all.loop_10 }],
    ['total of no objects', { Laser: all.total_0, [copy]: more.total_0 }],
    ['two words', { Laser: all.two, [copy]: more.two, 'WebAssembly by hand': by_hand.two, JavaScript: all.two_js }],
    ['a method of something held', { Laser: all.take, [copy]: more.take }],
    ['a text of 40 letters', { Laser: all.text, [copy]: more.text, JavaScript: all.text_js }],
    ['100 calls of a function of JavaScript', { Laser: all.ask, [copy]: more.ask }],
    ['1000 floats as a result', { Laser: all.squares, [copy]: more.squares, JavaScript: all.squares_js }],
    ['100 objects as a result', { Laser: all.made, [copy]: more.made, JavaScript: all.made_js }],
    ['a fault', { Laser: all.fault, [copy]: more.fault, JavaScript: all.fault_js }],
    ['begin and end one', { Laser: all.held, [copy]: more.held }],
  ]
  const now = () => { const t = process.threadCpuUsage(); return (t.user + t.system) * 1000 }
  const turn = (f, n) => { const t = now(); go(f, n); return (now() - t) / n }
  for (const [what, ways] of race) {
    const names = Object.keys(ways), times = names.map((k) => { let n = 10; while (turn(ways[k], n) * n < 3e6) n *= 2; turn(ways[k], n), turn(ways[k], n); return n })      // three milliseconds, because this clock counts microseconds
    for (let round = 0; round < 41; round++) for (let j = 0; j < names.length; j++) { const k = (j + round) % names.length; csv.push(`${what},${names[k]},${round},${times[k]},${turn(ways[names[k]], times[k]).toFixed(3)}`) }
  }
  writeFileSync(out, csv.join('\n') + '\n')
}
