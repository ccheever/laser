"""Sharing values with JavaScript, in Node and in whatever else is here: python3 -B tests/js.py [COUNT]. LLP 0068.012 has the rules.

`js/table.mjs` hands every kind of value over and back, COUNT times, and holds the answers against a model. `js/left.mjs` looks if anything is left
behind. `examples/js` has to say what is in its `said.txt`. Bun runs the same if there is one, and `tsc` (or what LASER_TSC names) reads the types.
Ibex needs its own sources, so its tests are in `one/js/bridge`."""
import json
import os
import re
import shutil
import subprocess as sp
import sys
import tempfile
import time
from pathlib import Path

from ended import run

HERE = Path(__file__).resolve().parent
R = HERE.parent
sys.path.insert(0, str(R))
HOSTS = [x for x in ("node", "bun") if shutil.which(x)]
COUNT = int(sys.argv[1]) if sys.argv[1:] else 300
LONG = 300 + COUNT // 3                                     # seconds, on a machine that is very busy

# What cannot go through is refused when it is built, with a reason. A `*` in front: the rest of the program is built all the same.
B = "record B:\n\tx: u32\npub fn f(edit b: B): b.x = 1\n"
REFUSED = [
    ("pub fn f(edit x: u32): x = 1", "f: x: it would change u32, and JavaScript cannot see that a word has changed, so give it back"),
    ("pub fn f(edit x: bool): x = true", "f: x: it would change bool, and JavaScript cannot see that a word has changed, so give it back"),
    ("sum S: A, B\npub fn f(edit x: S): x = S.B", "f: x: it would change S, and JavaScript cannot see that a word has changed, so give it back"),
    ("sum S: A, B(n: u32)\npub fn f(edit x: S): x = S.A", "f: x: it would change S, and JavaScript can only lend what lies in memory as words"),
    ("pub fn f(edit x: text): x.pop()", "f: x: it would change u8[+], and JavaScript has its own copy of that. Put it into a record, and JavaScript holds the record"),
    ("pub fn f(edit x: u32[+]): let _ = x.pop()", "f: x: it would change u32[+], and JavaScript has its own copy of that. Put it into a record, and JavaScript holds the record"),
    ("pub fn f(edit x: text[]): x[0].cut(0)", "f: x: it would change u8[+][], and JavaScript can only lend what lies in memory as words"),
    (f"*{B}record C:\n\tb: B\npub fn g(c: C) -> u32: return c.b.x", "g: c: C.b is a B, which JavaScript holds, so it cannot lie in something else"),
    (f"*{B}pub fn g(c: B[]) -> u32: return c[0].x", "g: c: JavaScript holds each B by itself, because a `pub fn` changes one. So it has no lists of them"),
    (f"*{B}pub fn g(x: u32) -> B[+]:\n\tvar all: B[+]\n\treturn all", "g: JavaScript holds each B by itself, because a `pub fn` changes one. So it has no lists of them"),
    ("extern fn ask(x: u32) -> u32[+]\npub fn f() -> u32: return ask(x: 1).len", "f: ask: ask would give u32[+], and JavaScript can only give a word back in the middle of a call"),
    ("extern fn ask(edit x: u32[])\npub fn f(edit x: u32[]): ask(edit x: x)", "f: ask: ask would change something of ours, and JavaScript is only shown it"),
    ("*record Box:\n\tx: u32\nextern fn ask(b: Box) -> u32\npub fn more(edit b: Box): b.x +%= 1\npub fn f(b: Box) -> u32: return ask(b)", "f: ask: ask would be shown a Box, and JavaScript only has those that it holds itself"),
    ("pub fn memory(x: u32) -> u32: return x", "p.lsr:1: JavaScript needs the name memory for something else here"),
    ("record B:\n\tx: u32\npub fn end(edit b: B): b.x = 1", "p.lsr:3: `end` and `constructor` are there for every B in JavaScript, so no function that takes one first can have this name"),
    ("pub fn f(shared n: u64) -> u64: return n.add(1)", "f: other threads may change n meanwhile, and JavaScript lends nothing like that"),
    ("fn f() -> u32: return 1", "p.lsr has no function that JavaScript can call"),
]

# TypeScript as the place where records are declared: what there is, and what has no counterpart until somebody asks for it.
SHAPES = """// What the page has.
import type { Place } from './other.ts'
import { something } from 'somewhere'
type u32 = number
type u64 = bigint
export type Side = 'Left' | "Right"
export type Id = u32
export interface Named {
  readonly id: Id,
  name: string
}
export interface Line extends Named {
  // from here
  from: Place; to: Place
  weights: Float32Array
  points: readonly Place[]
  near: Array<Id>
  corners: [Place, Place, Place]
  total: u64; side: Side
  ok: boolean
}
export type Shape =
  | { is: 'Nothing' }
  | { is: 'Circle'; at: Place; r: number }
  | { is: 'Many', lines: Line[] }
export interface Odd { m: Map<string, number> }
export interface Maybe { m?: number }
export type Big = { n: bigint }
export interface Loose { x: number | string }
export const f = (x: Named) => { type Inner = { a: 1 }; return x }
function type() { return `export interface Not { x: number }` }
export interface Last { a: number }
"""
USES = """use shapes
pub fn longest(lines: Line[]) -> Line or Side:
	if lines.len == 0: return Side.Left
	return copy(lines[0])
pub fn area(s: Shape) -> f64:
	match s:
		Circle(at, r): return r * r * 3 + at.x
		_: return 0
pub fn last(x: Last) -> f64: return x.a
"""
SAYS = """import { area, last, longest } from './out/uses.mjs'
const p = { x: 1, y: 2 }
const line = { id: 1, name: 'ä', from: p, to: p, weights: [1, 2], points: [p], near: [3], corners: [p, p, p], total: 5n, side: 'Left', ok: true }
const got = longest([line])
let why
try { longest([]) } catch (e) { why = `${e.name} ${e.why}` }
console.log(JSON.stringify([got.corners, got.total.toString(), got.near[0], got.side, area({ is: 'Circle', at: p, r: 2 }), area({ is: 'Many', lines: [line] }), last({ a: 7 }), why]))
"""
UNSAID = {"Odd": "Map has no counterpart here, at line 26", "Maybe": "m may be missing, and a field of a record never is, at line 27", "Big": "a bigint may be a u64 or an i64, so say which one: `type u64 = bigint`, at line 28",
          "Loose": "something that may be one of several types needs a name of its own, and `is` in each case, at line 29", "Inner": "", "Not": ""}


# A program in several C files, of which most are known from before. What it says has to be right all the same, also after its lines have moved.
MOVES = "record A:\n\tbs: B[+]\n\tx: u32\nrecord B:\n\ts: text\n" + "".join(f"""
fn deep{i}(n: u32) -> u32:
	if n == 0: return {i}
	return (deep{i}(n - 1) >> 1) +% n
pub fn down{i}(n: u32) -> u32: return deep{i}(n)
pub fn grown{i}(n: u32) -> A[+]:
	var all: A[+]
	for i in 0..<n:
		all.add(A(bs: [B(s: copy("ä"))], x: i))
	return all
pub fn at{i}(xs: u32[], i: u32) -> u32:
	return xs[i] + {i}
""" for i in range(5))
ASKS = """import * as lib from './out/moves.mjs'
for (let i = 0; i < 5; i++) for (const f of [() => lib['down' + i](10), () => lib['down' + i](1e9), () => JSON.stringify(lib['grown' + i](2)), () => lib['at' + i]([4], 0), () => lib['at' + i]([4], 1), () => lib['at' + i]([2 ** 32 - 1], 0)])
  try { console.log(f()) } catch (e) { console.log(e.message) }
"""


def moved(d):
    bad, tiny = "", {"LASER_UNITS": "200,200,1500,0", "LASER_CACHE": str(Path(d, "cache"))}
    Path(d, "asks.mjs").write_text(ASKS)
    for turn, text in enumerate([MOVES, "// one more\n// and another\n" + MOVES, MOVES.replace("+% n", "+% 2", 1)]):
        Path(d, "moves.lsr").write_text(text)
        got = []
        for how, env in ((["--whole"], {}), ([], tiny)):
            code, said = build("moves.lsr", "--wasm", "out", *how, cwd=d, env=env)
            bad += said
            got.append(run(["node", "asks.mjs"], LONG, cwd=d).stdout)
        if got[0] != got[1] or got[0].count("moves.lsr:") != 14 or got[0].count("\n") != 30:
            bad += f"turn {turn}: with one C file and with several:\n" + "".join(f"{a}   {b}\n" for a, b in zip(*(x.splitlines() for x in got)) if a != b)
    if len(list(Path(d, "cache").glob("*.o"))) < 5:
        bad += "this was not compiled as several C files\n"
    return bad


# JavaScript has no list this long to spare, so this calls the doors as Ibex does. What they say has the place of the function, whichever C file it is in.
TOO_LONG = """import ctypes, sys
class Arg(ctypes.Structure): _fields_ = [("v", ctypes.c_uint64), ("n", ctypes.c_uint64)]
lib = ctypes.CDLL(sys.argv[1])
for name in "total", "many":
    for n in 2 ** 31, 0:
        code = getattr(lib, "jscall_" + name)
        code.restype = ctypes.c_uint32
        code = code(ctypes.byref(Arg(8, n)), ctypes.create_string_buffer(64))
        print(name, code >> 24, code >> 16 & 255, code & 65535)
"""


def too_long(d):
    Path(d, "first.lsr").write_text("pub fn total(xs: u8[]) -> u64:\n\tvar sum: u64 = 0\n\tfor x in xs: sum += x\n\treturn sum\n")
    Path(d, "second.lsr").write_text("use first\n\npub fn many(xs: u8[]) -> u32: return xs.len\n")
    bad = ""
    for how, env in ((["--whole"], {}), ([], {"LASER_UNITS": "200,200,1500,0", "LASER_CACHE": str(Path(d, "cache"))})):
        code, said = build("second.lsr", "--js", "-o", "long.dylib", *how, cwd=d, env=env)
        done = run([sys.executable, "-c", TOO_LONG, Path(d, "long.dylib")], LONG)
        files = json.loads(re.search(rb'"files":(\[.*?\])', Path(d, "long.dylib").read_bytes())[1])
        want = "".join(f"{name} 12 {[Path(x).name for x in files].index(file)} {line}\n{name} 0 0 0\n" for name, file, line in (("total", "first.lsr", 1), ("many", "second.lsr", 3)))
        if done.stdout != want:
            bad += f"{how}: a list that is too long gives\n{said}{done.stdout}{done.stderr[-800:]}and it should be\n{want}"
    return bad


def theirs(d):
    """An array whose own `set` calls the module while results are copied back, a field that JavaScript would take for something else, and 3 MB on the stack."""
    Path(d, "theirs.lsr").write_text("record Odd: __proto__, x: u32\npub fn fill(edit a, b: u32[]):\n\tfor i in 0..<a.len: a[i] = 1\n\tfor i in 0..<b.len: b[i] = 2\n"
                                     "pub fn seen(xs: u32[]) -> u32: return xs.len\npub fn odd(xs: Odd[]) -> u32:\n\tvar n: u32 = 0\n\tfor x in xs: n +%= x.__proto__ +% x.x\n\treturn n\n"
                                     "pub fn large(x: u8) -> u8:\n\tvar b: u8[3000000]\n\tfor i in 0..<b.len: b[i] = x\n\treturn b[b.len - 1]\n")
    Path(d, "theirs.mjs").write_text("""globalThis.laser = { theirs: {} }
const { fill, seen, odd, Odd, large } = await import('./out/theirs.mjs'), shim = await import('./shim/theirs.mjs')
class Mine extends Uint32Array { set(xs, at) { for (let i = 0; i < 9; i++) seen(new Uint32Array(this.length).fill(999)); super.set(xs, at) } }
for (const n of [4, 40000]) { const a = new Mine(n), b = new Uint32Array(n); fill(a, b); console.log(a.every((x) => x === 1), b.every((x) => x === 2)) }
for (const c of [Odd.columns(2), shim.Odd.columns(2)]) { c.__proto__[1] = 7; console.log(Object.keys(c).join(), odd(c)) }
console.log(large(9))
""")
    Path(d, "shim").mkdir()
    said = build("theirs.lsr", "--wasm", "out", cwd=d)[1] + build("theirs.lsr", "--js", "-o", "shim/theirs.dylib", cwd=d)[1]
    return said + ends("what is theirs", "node", "theirs.mjs", cwd=d, want="true true\ntrue true\n__proto__,x 7\n__proto__,x 7\n9\n")


LATE = """record Flag: on: bool, n: u32
pub fn sum(xs: bool[], ys: u32[]) -> u32:
	var s: u32 = 0
	for b in xs:
		let v = u32(b)
		assert v == 0 or v == 1
		if b: s +%= 1
		if not b: s +%= 10
	for y in ys: s +%= y
	return s
pub fn turned(edit xs: bool[], ys: u32[]):
	for i in 0..<xs.len: xs[i] = not xs[i]
	if ys.len > 1 and xs.len > 0: xs[0] = ys[0] > 0
pub fn four(edit xs: bool[4], ys: u32[]) -> u32:
	var s: u32 = 0
	for b in xs: s +%= u32(b)
	xs[0] = ys.len > 1
	return s
pub fn rows(xs: Flag[], ys: u32[]) -> u32:
	var s: u32 = 0
	for x in xs: s +%= u32(x.on) *% x.n
	for y in ys: s +%= y
	return s
pub fn change(edit xs: Flag[], ys: u32[]) -> u32:
	var s: u32 = 0
	for i in 0..<xs.len:
		s +%= u32(xs[i].on)
		xs[i].on = not xs[i].on
	return s +% ys.len
"""
LATELY = """import { sum, turned, four, rows, change, Flag, memory } from './out/late.mjs'
const say = (f) => { try { return String(f()) } catch (e) { return e.message } }
const late = (then) => { const ys = [0]; Object.defineProperty(ys, 0, { get() { then(); return 0 } }); return ys }
const ours = () => { const xs = memory.array(Uint8Array, 4); xs.set([0, 1, 1, 0]); return xs }, copy = () => Uint8Array.of(0, 1, 1, 0)
const table = () => { const c = Flag.columns(3); c.on.set([1, 0, 1]), c.n.set([5, 6, 7]); return c }
const mixed = () => { const on = memory.array(Uint8Array, 3); on.set([1, 0, 1]); return { on, n: Uint32Array.of(5, 6, 7) } }
for (const x of [2, 1]) for (const [f, new_] of [[sum, ours], [turned, ours], [four, ours], [sum, copy], [rows, table], [change, table], [rows, mixed], [change, mixed]]) {
  const a = new_(), on = a.on ?? a
  console.log(f.name, say(() => f(a, late(() => on[1] = x))), [...on].join(''))
}
"""


def bools_late(d):
    """What lies in the memory of the module already is looked at when no getter of another argument can write to it any more."""
    Path(d, "late.lsr").write_text(LATE)
    Path(d, "late.mjs").write_text(LATELY)
    no = lambda f, x: f"{f}: xs{x}[1]: expected 0 or 1, found 2"
    want = [f"sum {no('sum', '')} 0210", f"turned {no('turned', '')} 0210", f"four {no('four', '')} 0210", "sum 22 0210", *(f"{f} {no(f, '.on')} 121" for f in ("rows", "change", "rows", "change")),
            "sum 22 0110", "turned undefined 1001", "four 2 0110", "sum 22 0110", "rows 18 111", "change 4 000", "rows 18 111", "change 4 000"]
    return build("late.lsr", "--wasm", "out", cwd=d)[1] + "".join(ends(f"bools that change late, in {x}", x, "late.mjs", cwd=d, want="\n".join(want) + "\n") for x in HOSTS)


GROWN = """record Row: a: u32
pub fn first(r: Row, edit xs: u32[], ys: u32[]) -> u32:
	xs[0] = 7
	return ys[0] +% r.a
pub fn last(edit xs: u32[], ys: u32[], r: Row) -> u32:
	xs[0] = 7
	return ys[0] +% r.a
pub fn beside(edit xs: u32[], ys: u32[], more: u8[]) -> u32:
	xs[0] = 7
	return ys[0] +% more[0]
pub fn columns(edit rs: Row[], ys: u32[], more: u8[]) -> u32:
	rs[0].a = 7
	return ys[0] +% more[0]
extern fn ping(n: u32) -> u32
record Lists: xs, ys: u32[+]
record Four: more: u32[+], four: u32[4]
pub fn asks(edit xs: u32[]) -> u32:
	xs[0] += 1
	return ping(xs.len) +% xs[0]
pub fn lists(r: Lists) -> u32: return r.xs[0] +% r.ys[r.ys.len - 1]
pub fn four(r: Four) -> u32: return r.more[0] +% r.four[3]
pub fn known(more: u32[], edit xs: u32[4]) -> u32:
	xs[0] += 1
	return more[0] +% xs[3]
pub fn known_js(more: u32[], edit xs: u32[4]) -> u32:
	xs[0] += 1
	return ping(more[0]) +% xs[3]
pub fn one_column(more: u32[], edit xs: u32[]) -> u32:
	xs[0] += 1
	return more[0] +% xs[xs.len - 1]
pub fn meet_known(more: u32[], xs: u32[4], edit ys: u32[]) -> u32:
	ys[0] += 1
	return more[0] +% xs[0]
pub fn meet_js(more: u32[], edit xs, ys: u32[]) -> u32:
	xs[0] += 1
	ys[1] += 1
	return ping(more[0])
pub fn meet_rows(more: u32[], rs: Row[], edit ys: u32[]) -> u32:
	ys[0] += 1
	return ping(more[0]) +% rs[0].a
"""
GROWS = """const { Memory } = WebAssembly
WebAssembly.Memory = function (x) { if (x.initial > 256) throw new RangeError('so much is not there'); return new Memory(x) }
const { first, last, beside, columns, memory } = await import('./out/grown.mjs')
const say = (f) => { try { return String(f()) } catch (e) { return e.message } }
for (const [name, f] of [['first', (r, x, y) => first(r, x, y)], ['last', (r, x, y) => last(x, y, r)]]) for (const size of [4, 16]) {
  const all = new ArrayBuffer(8, { maxByteLength: 64 }), xs = new Uint32Array(all, 4), ys = new Uint32Array(all, 0, 1), zs = new Uint32Array(all, 4)
  const small = new ArrayBuffer(4, { maxByteLength: 64 }), a = new Uint32Array(small), b = new Uint32Array(small, 4)
  console.log(name, say(() => f({ a: 1 }, xs, ys)), xs[0], say(() => f({ a: 1 }, xs, zs)), say(() => f({ get a() { small.resize(size); return 1 } }, a, b)), a[0])
}
const less = new ArrayBuffer(32, { maxByteLength: 64 }), xs = new Uint32Array(less, 0, 4)
console.log('less', say(() => last(xs, new Uint32Array(less, 0, 8), { get a() { less.resize(16); return 1 } })), xs[0])
for (const [f, most] of [[beside, 40_000_000], [columns, 120_000_000]]) for (const size of [1, most]) {
  const xs = memory.array(Uint32Array, 4), [one, two] = [0, 1].map(() => new Uint32Array(xs.buffer, xs.byteOffset, 4))
  console.log(f.name, size, say(() => f(f === columns ? { a: one } : one, two, new Uint8Array(size))))
}
const { asks, lists, four, memory: ours } = await import('./out/grown.mjs?again')
let n = 3_000_000                                           // each is twice the one before, so there is never room for a copy, and the memory grows while this call takes its arguments
for (const f of [(x) => asks(x, { ping: (n) => n }), (x) => lists({ xs: x, ys: [1, 2, 3] }), (x) => lists({ xs: new Uint32Array(n).fill(4), ys: x }), (x) => four({ more: new Uint32Array(n).fill(4), four: x })]) {
  n *= 2
  const x = ours.array(Uint32Array, f.toString().includes('four: x') ? 4 : n)
  x[0] = 10, x[x.length - 1] = 20
  console.log('ours', say(() => f(x)), x.length, ours.renew(x)[0])
  ours.free(x)
}
// The same again with more forms, each in a module of its own, as the last memory has room by now.
const js = { ping: (n) => n }, forms = {
  known: [(m, x, more) => m.known(more, x)], known_js: [(m, x, more) => m.known_js(more, x, js)],
  column: [(m, x, more) => m.one_column(more, x), 1], in_object: [(m, x, more) => m.columns({ a: x }, [5], Uint8Array.from(more)), 1],
  meet_known: [(m, x, more) => m.meet_known(more, x, x)], meet_js: [(m, x, more) => m.meet_js(more, x, x, js)], meet_rows: [(m, x, more) => m.meet_rows(more, { a: x }, x, js)], meet_column: [(m, x, more) => m.meet_rows(more, { a: x }, x, js), 1],
  part: [(m, x, more) => m.one_column(more, x.subarray(1))], part_js: [(m, x, more) => m.known_js(more, x.subarray(0), js)],
}
for (const [name, [f, column]] of Object.entries(forms)) for (const size of [4, 9_000_000]) {
  const m = await import(`./out/grown.mjs?${name}${size}`), rows = m.Row.columns(4), x = column ? rows.a : m.memory.array(Uint32Array, 4)
  x.set([10, 20, 30, 40])
  const said = say(() => f(m, x, new Uint32Array(size).fill(3)))
  console.log(name, size, said, x.length, [...column ? rows.a : m.memory.renew(x)].join())
  if (column) console.log(say(() => m.memory.free(x)), say(() => m.memory.renew(x)[3]))
}
"""


def grown(d):
    """Two arrays that look at the rest of one buffer don't meet, but a getter of another argument can make that longer, and then they do. So this is asked last. And it can make it shorter, or the memory of the
    module has to grow for another argument: then nobody sees any more that they did meet, and where they were was noted."""
    Path(d, "grown.lsr").write_text(GROWN)
    Path(d, "grown.mjs").write_text(GROWS)
    meet = lambda f: f"{f}: ys is the same memory as xs, and one of them may change"
    want = "".join(f"{f} 1 7 {meet(f)} {end}\n" for f in ("first", "last") for end in (f"stopped: there is no such element, grown.lsr:{4 if f == 'first' else 7} 7", f"{meet(f)} 0"))
    want += f"less {meet('last')} 0\n" + "".join(f"{f} {n} {f}: ys is the same memory as {x}, and one of them may change\n" for f, x, most in (("beside", "xs", 40000000), ("columns", "rs.a", 120000000)) for n in (1, most))
    want += "ours 6000011 0 11\nours 13 0 10\nours 24 0 10\nours 24 0 10\n"
    met = lambda f, a, b: f"{f}: {b} is the same memory as {a}, and one of them may change"
    gone = "known_js: xs: expected a Uint32Array with 4 elements, because this may change, found Uint32Array. It shows the memory of this module as it was before it grew, so make it anew, from what memory.renew gives"
    for name, said, first in (("known", "43", 11), ("known_js", "43", 11), ("column", "43", 11), ("in_object", "8", 7), ("meet_known", met("meet_known", "xs", "ys"), 10), ("meet_js", met("meet_js", "xs", "ys"), 10),
                              ("meet_rows", met("meet_rows", "rs.a", "ys"), 10), ("meet_column", met("meet_rows", "rs.a", "ys"), 10), ("part", "43", 10), ("part_js", ("43", gone), (11, 10))):
        for i, size in enumerate((4, 9000000)):
            one = lambda x: x[i] if type(x) is tuple else x
            want += f"{name} {size} {one(said)} {(4, 0)[i]} {one(first)},{21 if name == 'part' else 20},30,40\n"
            want += "memory.free: this is no array from memory.array, or it is given back already 40\n" * (name in ("column", "in_object", "meet_column"))
    return build("grown.lsr", "--wasm", "out", cwd=d)[1] + "".join(ends(f"a buffer that grows, in {x}", x, "grown.mjs", cwd=d, want=want) for x in HOSTS)


def grows_always(d):
    """The same calls to a module whose memory never grows and to one whose memory always does."""
    said = build(HERE / "js/growing.lsr", "--wasm", "out", cwd=d)[1]
    shutil.copy(HERE / "js/growing.mjs", d)
    for x in HOSTS:
        done = run([x, "growing.mjs", "1", str(min(8000, max(3000, 10 * COUNT)))], LONG, cwd=d)
        said += "" if re.search(r"calls: \d{4,} ran, \d{3,} were refused by both, \d+ had a part that got lost, 0 wrong\n$", done.stdout) else f"growing.mjs in {x}: {done.stdout[-3000:]}{done.stderr[-1500:]}\n"
    return said


def named_alike(d):
    """Two types that are one for C, and a function that is called as one of them is there. What JavaScript hears about it has the names of the program, however it is built."""
    Path(d, "alike.lsr").write_text("record UserId: v: u32\nrecord PostId: v: u32\nfn same(x: T) -> T: return x\npub fn T_UserId(u: UserId, G_PostId: PostId) -> u32: return same(u).v +% same(G_PostId).v\n")
    said, got = "", []
    for how in ["--whole"], []:
        said += build("alike.lsr", "--js", "-o", "alike.dylib", *how, cwd=d)[1]
        got.append(run([sys.executable, "-c", "import ctypes, sys; print(ctypes.string_at(ctypes.addressof(ctypes.c_char.in_dll(ctypes.CDLL(sys.argv[1]), 'js_about'))).decode())", Path(d, "alike.dylib")], LONG).stdout)
    for text in got:
        f, = json.loads(text)["functions"]
        said += "" if (f["name"], *(p["type"] for p in f["takes"])) == ("T_UserId", "UserId", "PostId") else f"this should have the names of the program: {text}"
    return said


def broken(d):
    """LLVM 22 itself breaks on this question to lanes. So it is built once more without optimization, in one piece and in several."""
    Path(d, "asks.lsr").write_text("pub fn differ(a, b: u32[4]) -> bool: return u32x4(a).gt(u32x4(b)).add_sat(u32x4(b)).ne(u32x4(b)).all()\n")
    Path(d, "says.mjs").write_text("import { differ } from './out/asks.mjs'\nconst u = (...x) => Uint32Array.of(...x)\nconsole.log(differ(u(1, 2, 3, 4), u(0, 1, 2, 3)), differ(u(1, 2, 3, 4), u(0, 1, 3, 3)))\n")
    bad = ""
    for how in ["--whole"], []:
        code, said = build("asks.lsr", "--wasm", "out", *how, cwd=d)
        bad += ends(f"a question that breaks Clang, built {how}", "node", "says.mjs", cwd=d, want="true false\n") + (f"{how}: {said}\n" if code else "")
    return bad


def build(file, *how, cwd=None, env={}):
    done = run([sys.executable, "-B", R / "laser.py", "build", file, *how], LONG, cwd=cwd, env={**os.environ, **env})
    return done.returncode, done.stdout + done.stderr


def ends(what, *command, cwd, want=None):
    """What is wrong with how this ends, or nothing."""
    try:
        done = run(command, LONG, cwd=cwd)
    except sp.TimeoutExpired:
        return f"{what}: it does not end\n"
    if done.returncode or want is not None and done.stdout != want:
        said = "\n".join(x for x in (done.stdout + done.stderr).split("\n") if not x.endswith("% fine") or x.startswith("WRONG"))
        return f"{what}: it ended with {done.returncode}\n{said[-2500:]}\n"
    return ""



# One that starts another, and both go on for ever. Whatever ends the first has to end the second.
ENDLESS = """import subprocess, sys
p = subprocess.Popen([sys.executable, "-c", "while True: pass"])
print(p.pid, file=open("pid", "w"), flush=True)
p.wait()"""
STARTS = f"""import sys
sys.path.insert(0, {str(HERE)!r})
from ended import run
run([sys.executable, "-c", {ENDLESS!r}], 600)"""


def all_end(d):
    pid, bad = Path(d, "pid"), ""

    def there():
        said = sp.run(["ps", "-o", "stat=", "-p", pid.read_text().strip()], capture_output=True, text=True).stdout.strip()
        return said and said[0] != "Z"

    def until(what):
        end = time.time() + 60
        while not what() and time.time() < end:
            time.sleep(0.05)
        return what()
    for seconds in 2, 60:                                   # which is not enough to begin with if the machine is very busy
        try:
            run([sys.executable, "-c", ENDLESS], seconds, cwd=d)
            bad += "something without an end has ended\n"
        except sp.TimeoutExpired:
            if pid.exists():
                break
    if not pid.exists() or not until(lambda: not there()):
        bad += "a child of what ran out of time is still there, or never was\n"
    pid.unlink(missing_ok=True)
    p = sp.Popen([sys.executable, "-c", STARTS], cwd=d)
    if not until(lambda: pid.exists() and pid.read_text()):
        bad += "nothing has begun\n"
    p.terminate()
    p.wait()
    return bad if until(lambda: not there()) else bad + "a child of what somebody has ended is still there\n"


def refused(d):
    bad = ""
    for text, why in REFUSED:
        Path(d, "p.lsr").write_text(text.lstrip("*") + "\n")
        code, said = build("p.lsr", "--wasm", "out", cwd=d)
        if why not in said or (code == 0) != text.startswith("*"):
            bad += f"this should be refused with `{why}`:\n{text}\nand it ended with {code}: {said}\n"
        if code == 0 and f"// {why.split(':')[0]} is not here: " not in Path(d, "out/p.d.mts").read_text():
            bad += f"the types do not say that this is missing: {why}\n"
    return bad


def from_typescript(d):
    Path(d, "other.ts").write_text("export interface Place { x: number; y: number }\n")
    Path(d, "shapes.ts").write_text(SHAPES)
    Path(d, "uses.lsr").write_text(USES)
    Path(d, "says.mjs").write_text(SAYS)
    code, said = build("uses.lsr", "--wasm", "out", cwd=d)
    if code or said:
        return f"records from TypeScript: {said}\n"
    corner = {"x": 1, "y": 2}
    want = json.dumps([[corner] * 3, "5", 3, "Left", 13, 0, 7, "Side Left"], separators=(",", ":")) + "\n"
    bad = "".join(ends(f"records from TypeScript in {x}", x, "says.mjs", cwd=d, want=want) for x in HOSTS)
    for name, why in UNSAID.items():
        Path(d, "one.lsr").write_text(f"use shapes\npub fn f(x: {name}) -> u32: return 1\n")
        said = build("one.lsr", "--wasm", "out", cwd=d)[1]
        if f"one.lsr:2: there is no type {name}{'. shapes.ts has one, but ' * bool(why)}{why}\n" != said:
            bad += f"{name} should be refused with `{why}`, and this is said: {said}"
    return bad


def main():
    count = str(COUNT)
    if "node" not in HOSTS:
        print("no node, so nothing was tried")
        return 0
    import js_wasm
    import laser
    try:
        js_wasm.tools(laser)
    except laser.Mistakes as e:
        print(f"nothing was tried: {e}")
        return 0
    with tempfile.TemporaryDirectory(prefix="laser_js_") as d:
        bad = refused(d) + from_typescript(d) + moved(d) + too_long(d) + broken(d) + theirs(d) + bools_late(d) + grown(d) + grows_always(d) + named_alike(d) + all_end(d)
        code, said = build(HERE / "js/kinds.lsr", "--wasm", d)
        if code or said:
            print(bad, said)
            return 1
        Path(d, "ibex").mkdir()
        code, said = build(HERE / "js/kinds.lsr", "--js", "-o", Path(d, "ibex/kinds.dylib"))      # nobody runs it here, but Clang has to like it
        bad += said or "it doesn't build for Ibex\n" * bool(code)
        for f in ("table.mjs", "left.mjs", "right.mts"):
            shutil.copy(HERE / "js" / f, d)
        bad += "".join(ends(f"table.mjs in {x}", x, "table.mjs", count, cwd=d) for x in HOSTS)
        bad += ends("left.mjs", "node", "--expose-gc", "left.mjs", cwd=d)
        if tsc := os.environ.get("LASER_TSC") or shutil.which("tsc"):
            bad += ends("the types", tsc, "--strict", "--noUncheckedIndexedAccess", "--noEmit", "--target", "esnext", "--module", "nodenext", "right.mts", cwd=d)
        shop = Path(d, "shop")
        shutil.copytree(R / "examples/js", shop, ignore=shutil.ignore_patterns("out"))
        code, said = build("shop.lsr", "--wasm", "out", cwd=shop)
        want = (shop / "said.txt").read_text()
        bad += said + "".join(ends(f"examples/js in {x}", x, "main.mjs", cwd=shop, want=want) for x in HOSTS)
        if "bun" in HOSTS:                                  # which also makes one file for a browser
            bad += ends("one file of examples/js", "bun", "build", "main.mjs", "--target", "browser", "--minify", "--outfile", Path(d, "one.mjs"), cwd=shop) or ends("one file of examples/js in node", "node", Path(d, "one.mjs"), cwd=d, want=want)
    print(bad or f"as it should be in {' and '.join(HOSTS)}{', and so are the types' if tsc else ', and nobody has read the types, because there is no tsc'}")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
