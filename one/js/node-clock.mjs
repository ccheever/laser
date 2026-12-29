// What a call costs in Node, beside the same loop in JavaScript. There is no limit for this in the RFC. The rule is that of README.md: thread CPU
// time, 41 rounds, each way once in every round, the median ratio and where the true one lies in 97 of 100 cases.
//
//     node one/js/node-clock.mjs           writes node-clock.csv and node-clock.txt
import { execFileSync } from 'node:child_process'
import { cpSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'

const here = fileURLToPath(new URL('.', import.meta.url)), folder = mkdtempSync(join(tmpdir(), 'laser_node_'))
execFileSync('python3', ['-B', join(here, '../../r/laser.py'), 'build', join(here, 'bridge/rows.lsrr'), '--wasm', join(folder, 'a')], { stdio: 'inherit' })
cpSync(join(folder, 'a'), join(folder, 'b'), { recursive: true })
const [lib, again] = [await import(join(folder, 'a/rows.mjs')), await import(join(folder, 'b/rows.mjs'))]

const rows = (n) => Array.from({ length: n }, (_, i) => ({ id: i, price: i % 997, qty: i % 13, active: i % 3 !== 0 }))
function total(rows) { let sum = 0; for (let i = 0; i < rows.length; i++) { const r = rows[i]; if (r.active) sum += r.price * r.qty } return sum }
function sum(xs) { let sum = 0; for (let i = 0; i < xs.length; i++) sum += xs[i]; return sum }
function divide(a, b) { return Math.floor(a / b) }
const own = Float64Array.from({ length: 1000 }, (_, i) => i + 0.5), inside = lib.memory.array(Float64Array, 1000), inside2 = again.memory.array(Float64Array, 1000)
inside.set(own), inside2.set(own)
const [ten, thousand] = [rows(10), rows(1000)]
const work = [
  ['total of 1000 objects', { Laser: () => lib.total(thousand), 'the second copy of Laser': () => again.total(thousand), JavaScript: () => total(thousand) }],
  ['total of 10 objects', { Laser: () => lib.total(ten), 'the second copy of Laser': () => again.total(ten), JavaScript: () => total(ten) }],
  ['1000 floats in the memory of the module', { Laser: () => lib.sum_f64(inside), 'the second copy of Laser': () => again.sum_f64(inside2), 'Laser with an array from outside': () => lib.sum_f64(own), JavaScript: () => sum(own) }],
  ['a call with two words', { Laser: () => lib.divide(7, 2), 'the second copy of Laser': () => again.divide(7, 2), JavaScript: () => divide(7, 2) }],
]
const now = () => { const t = process.threadCpuUsage(); return (t.user + t.system) * 1000 }
const middle = (x) => { x = [...x].sort((a, b) => a - b); return [x[20], x[13], x[27]] }
const csv = ['workload,way,round,calls,ns_per_call'], text = []
let kept = 0
for (const [what, ways] of work) {
  const names = Object.keys(ways), all = names.map(() => []), times = []
  const turn = (k, n) => { const f = ways[names[k]], t = now(); let x; for (let i = 0; i < n; i++) x = f(); kept += x; return (now() - t) / n }
  const right = ways[names[0]]()
  for (const k of names.keys()) {
    if (ways[names[k]]() !== right) throw new Error(`${what}: ${names[k]} gives something else`)
    let n = 100
    while (turn(k, n) * n < 3e6) n *= 2                     // three milliseconds, because this clock counts microseconds
    times.push(n), turn(k, n), turn(k, n)
  }
  for (let round = 0; round < 41; round++) for (let j = 0; j < names.length; j++) { const k = (j + round) % names.length, t = turn(k, times[k]); all[k][round] = t; csv.push(`${what},${names[k]},${round},${times[k]},${t.toFixed(3)}`) }
  text.push(`${what}: ns for a call, and how much of the others that is`)
  names.forEach((name, k) => { const [m] = middle(all[k]), [r, a, b] = middle(all[0].map((t, i) => t / all[k][i])); text.push(`  ${name.padEnd(36)}${m.toFixed(1).padStart(12)}   ${r.toFixed(3)} [${a.toFixed(3)}, ${b.toFixed(3)}]`) })
}
writeFileSync(join(here, 'node-clock.csv'), csv.join('\n') + '\n')
writeFileSync(join(here, 'node-clock.txt'), text.join('\n') + '\n')
console.log(text.join('\n'))
rmSync(folder, { recursive: true })
process.exit(kept === 0 ? 1 : 0)
