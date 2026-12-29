// The same functions as WebAssembly in Node. What a function gives for which value is the business of `r/tests/js`. Here is what only this host has:
// memory of its own, stops that the engine finds by itself, and another engine.
//
//     node one/js/bridge/tests/node.mjs
import { execFileSync, spawnSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { tmpdir } from 'node:os'
import { join } from 'node:path'
import { fileURLToPath } from 'node:url'
import vm from 'node:vm'

const here = fileURLToPath(new URL('..', import.meta.url)), folder = mkdtempSync(join(tmpdir(), 'laser_node_'))
const laser = process.env.LASER ?? join(here, '../../../r/laser.py')
execFileSync('python3', ['-B', laser, 'build', join(here, 'rows.lsrr'), '--wasm', folder], { stdio: 'inherit' })
const lib = await import(join(folder, 'rows.mjs')), { memory } = lib
vm.runInThisContext(readFileSync(join(here, 'tests/odd.js'), 'utf8'))
const page = vm.runInThisContext('({ list_of_rows, all_kinds })')

let wrong = 0, held = 0
function check(fine, what) { held++; if (!fine && wrong++ < 20) console.log(`WRONG ${what}`) }
function same(got, want, what) { check(got === want, `${what}: ${got}, and it should be ${want}`) }
function throws(f, kind, text) { try { f() } catch (e) { return same(`${e instanceof kind} ${e.message}`, `true ${text}`, text) } check(false, `nothing is thrown, and not ${text}`) }

// 1. Stops leave nothing behind.
const rows = page.list_of_rows(50)
const at = (text) => 1 + readFileSync(join(here, 'rows.lsrr'), 'utf8').split('\n').findIndex((l) => l.includes(text))
// Blocks of a size that nobody else asks for lie where the memory was not used before. So two of them say how far that moved in between.
let end
for (let i = 0; i < 10000; i++) {
  if (i === 100) end = memory.array(Uint8Array, 1 << 22).byteOffset + (1 << 23) + 16      // with its head it takes the next power of two
  throws(() => lib.squares(1000, 1000), Error, `stopped: there is no such element, rows.lsrr:${at('xs[last]')}`)
  throws(() => lib.divide(1, 0), Error, `stopped: the result does not fit, rows.lsrr:${at('pub fn divide')}`)
  throws(() => lib.pick(rows, 50), Error, `stopped: there is no such element, rows.lsrr:${at('let r = rows[i]')}`)
  if (i % 10 === 0) throws(() => lib.endless(1), Error, `stopped: does not end, rows.lsrr:${at('return down(n) + 1')}`)
  same([lib.squares(100, 7), lib.count(rows), lib.deep(rows)].join(), '328357,1225,1225', 'the next call')
}
same(memory.array(Uint8Array, 1 << 23).byteOffset, end, 'where unused memory begins after 9,900 more')

// The frame of a function that stops is given back. All of them together would be 40 times as large as the stack.
for (let i = 0; i < 10000; i++) {
  throws(() => lib.framed(i, 1024 + i), Error, `stopped: there is no such element, rows.lsrr:${at('return xs[at]')}`)
  same(lib.framed(i, 5), i ^ 5, 'a frame after that')
}
// Products of large words. JavaScript's bigints say what is right.
{
  let state = 88172645463325252n, fit = 0
  const word = () => { state ^= state << 13n & 0xffffffffffffffffn; state ^= state >> 7n; state ^= state << 17n & 0xffffffffffffffffn; return state >> BigInt(Number(state & 63n)) }
  const held = (name, a, b, right, fits) => { if (fits) fit++, same(lib[name](a, b), right, `${name} of ${a} and ${b}`); else throws(() => lib[name](a, b), Error, `stopped: the result does not fit, rows.lsrr:${at(name === 'product' ? 'pub fn product(' : 'pub fn product_i64(')}`) }
  for (let i = 0; i < 50000; i++) {
    const a = word(), b = word(), c = BigInt.asIntN(64, a), d = BigInt.asIntN(64, b)
    held('product', a, b, a * b, a * b < 1n << 64n)
    held('product_i64', c, d, c * d, BigInt.asIntN(64, c * d) === c * d)
  }
  check(fit > 20000 && fit < 80000, `${fit} of 100,000 products fit`)
}

// 2. Arrays in the module's own memory. They stay as they are, also when a function needs much more. And once more where an engine gave only 32 pages, so
// that the memory has to grow, and then all arrays in it have lost their elements.
const small = readFileSync(join(folder, 'rows.mjs'), 'utf8').replace('pages = 1 << 14, code', 'pages = 32, code')
writeFileSync(join(folder, 'small.mjs'), small)
for (const [lib, grows] of [[await import(join(folder, 'rows.mjs')), false], [await import(join(folder, 'small.mjs')), true]]) {
  const { memory } = lib
  let xs = memory.array(Float64Array, 1000)
  check(xs.every((x) => x === 0), 'an array begins with zeros')
  for (let i = 0; i < 1000; i++) xs[i] = i / 2
  const part = xs.subarray(10, 20)
  same(lib.sum_f64(xs), 249750, 'an array in memory')
  same(lib.sum_f64(part), 72.5, 'a part of one')
  same(lib.at(xs, 7), 3.5, 'an element')
  same(memory.renew(xs), xs, 'there is nothing to renew')
  same(lib.squares(200000, 5), 2666646666700005, 'a list that needs more memory')
  same(xs.length, grows ? 0 : 1000, 'did JavaScript take it away?')
  if (!grows) same(lib.sum_f64(xs) + xs[7], 249753.5, 'nothing has happened to it')
  if (grows) {
  throws(() => lib.sum_f64(xs), TypeError, 'sum_f64: xs: the memory of this typed array is gone, or shorter than it was. The memory of the module has grown, so take what memory.renew gives for it')
  throws(() => lib.sum_f64(part), TypeError, 'sum_f64: xs: the memory of this typed array is gone, or shorter than it was')
  }
  xs = memory.renew(xs)
  same(lib.sum_f64(xs), 249750, 'and nothing is lost')
  // Room for a large second argument must not take the first one away while the call is made.
  const text = memory.array(Uint8Array, 5), large = page.list_of_rows(300000)
  same(lib.both(large, [], text), 299999 * 150000 * 1000 + 5, 'a large list beside an array in memory')
  memory.free(memory.renew(xs))
  throws(() => memory.free(xs), TypeError, 'memory.free: this is no array from memory.array, or it is given back already')
  throws(() => memory.array(Array, 1), TypeError, 'memory.array: the first argument is a kind of typed array, like Float64Array')
  throws(() => memory.array(Uint8Array, -1), RangeError, 'memory.array: the second argument is how many elements it has')
  throws(() => memory.array(Float64Array, 0x7fffffff), RangeError, 'there is no memory left for this')
  // Columns are there again after that, by themselves.
  const cols = lib.Row.columns(3)
  cols.price.set([5, 6, 7]), cols.qty.fill(1), cols.active.fill(1)
  const was = cols.price
  lib.squares_of(2000000)
  same(was.length, grows ? 0 : 3, 'the memory has grown')
  same(lib.total(cols) + cols.price[2], 25, 'columns')
  memory.free(cols)
  throws(() => lib.total(cols), TypeError, 'total: rows: these columns were given back')
  for (const [kind, T] of Object.entries(page.all_kinds())) {
    const a = memory.array(T, 9), big = kind.endsWith('64') && kind !== 'f64'
    for (let i = 0; i < 9; i++) a[i] = big ? BigInt(i) : i
    check(lib[`sum_${kind}`](a) == 36, `sum_${kind} in memory`)
    memory.free(a)
  }
}

// 3. A trap of a proxy in a browser may call in while an argument is read. Node can tell a proxy, so this goes by way of a function that runs out of stack
// at any point of a call instead.
{
  let fine = 0, full = 0
  function down(n) { try { return down(n + 1) } finally { try { fine += lib.count(rows) === 1225 } catch (e) { check(e instanceof RangeError || /^stopped: does not end/.test(e.message), `at the end of the stack: ${e}`), full++ } } }
  for (let i = 0; i < 20; i++) try { down(0) } catch (e) { check(e instanceof RangeError, String(e)) }
  check(fine > 1000 && full > 0, `at the end of the stack: ${fine} calls were fine, ${full} had no room`)
  same(lib.squares(100, 7), 328357, 'and after that')
}

// 4. Another engine, as a browser would see it.
const jsc = '/System/Library/Frameworks/JavaScriptCore.framework/Versions/Current/Helpers/jsc'
if (existsSync(jsc)) {
  const browser = `globalThis.TextEncoder ??= class {
      encode(s) { return Uint8Array.from(unescape(encodeURIComponent(s)), (c) => c.charCodeAt(0)) }
      encodeInto(s, to) { const b = this.encode(s); to.set(b); return { read: s.length, written: b.length } }
    }
    globalThis.TextDecoder ??= class { decode(b) { return decodeURIComponent(escape(Array.from(b, (c) => String.fromCharCode(c)).join(''))) } }`
  copyFileSync(join(here, 'tests/jsc.mjs'), join(folder, 'jsc.mjs'))
  const said = spawnSync(jsc, ['-e', browser, '-m', join(folder, 'jsc.mjs')], { encoding: 'utf8', timeout: 900000, killSignal: 'SIGKILL' })
  console.log((said.stdout + said.stderr).trim())
  // And every kind of value there.
  execFileSync('python3', ['-B', laser, 'build', join(here, '../../../r/tests/js/kinds.lsrr'), '--wasm', folder], { stdio: 'inherit' })
  copyFileSync(join(here, '../../../r/tests/js/table.mjs'), join(folder, 'table.mjs'))
  const table = spawnSync(jsc, ['-e', browser + ';globalThis.COUNT = 2000; globalThis.done = (t) => print(t.split("\\n").filter((l) => !/^\\w.* fine$/.test(l)).join("\\n"))', '-m', join(folder, 'table.mjs')], { encoding: 'utf8', timeout: 900000, killSignal: 'SIGKILL' })
  console.log(`every kind of value in JavaScriptCore: ${(table.stdout + table.stderr).trim().slice(0, 3000)}`)
  check(table.stdout.endsWith('all right\n'), 'JavaScriptCore')
  check(said.stdout.includes(', 0 wrong'), 'JavaScriptCore')
}
rmSync(folder, { recursive: true })
console.log(`${held} checks, ${wrong} wrong`)
process.exit(wrong ? 1 : 0)
