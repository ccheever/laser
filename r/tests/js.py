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
    ("pub fn memory(x: u32) -> u32: return x", "p.lsrr:1: JavaScript needs the name memory for something else here"),
    ("record B:\n\tx: u32\npub fn end(edit b: B): b.x = 1", "p.lsrr:3: `end` and `constructor` are there for every B in JavaScript, so no function that takes one first can have this name"),
    ("pub fn f(shared n: u64) -> u64: return n.add(1)", "f: other threads may change n meanwhile, and JavaScript lends nothing like that"),
    ("fn f() -> u32: return 1", "p.lsrr has no function that JavaScript can call"),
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
        Path(d, "moves.lsrr").write_text(text)
        got = []
        for how, env in ((["--whole"], {}), ([], tiny)):
            code, said = build("moves.lsrr", "--wasm", "out", *how, cwd=d, env=env)
            bad += said
            got.append(run(["node", "asks.mjs"], LONG, cwd=d).stdout)
        if got[0] != got[1] or got[0].count("moves.lsrr:") != 14 or got[0].count("\n") != 30:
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
    Path(d, "first.lsrr").write_text("pub fn total(xs: u8[]) -> u64:\n\tvar sum: u64 = 0\n\tfor x in xs: sum += x\n\treturn sum\n")
    Path(d, "second.lsrr").write_text("use first\n\npub fn many(xs: u8[]) -> u32: return xs.len\n")
    bad = ""
    for how, env in ((["--whole"], {}), ([], {"LASER_UNITS": "200,200,1500,0", "LASER_CACHE": str(Path(d, "cache"))})):
        code, said = build("second.lsrr", "--js", "-o", "long.dylib", *how, cwd=d, env=env)
        done = run([sys.executable, "-c", TOO_LONG, Path(d, "long.dylib")], LONG)
        files = json.loads(re.search(rb'"files":(\[.*?\])', Path(d, "long.dylib").read_bytes())[1])
        want = "".join(f"{name} 12 {[Path(x).name for x in files].index(file)} {line}\n{name} 0 0 0\n" for name, file, line in (("total", "first.lsrr", 1), ("many", "second.lsrr", 3)))
        if done.stdout != want:
            bad += f"{how}: a list that is too long gives\n{said}{done.stdout}{done.stderr[-800:]}and it should be\n{want}"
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
        return f"{what}: it ended with {done.returncode}\n{(done.stdout + done.stderr)[-2500:]}\n"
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
        Path(d, "p.lsrr").write_text(text.lstrip("*") + "\n")
        code, said = build("p.lsrr", "--wasm", "out", cwd=d)
        if why not in said or (code == 0) != text.startswith("*"):
            bad += f"this should be refused with `{why}`:\n{text}\nand it ended with {code}: {said}\n"
        if code == 0 and f"// {why.split(':')[0]} is not here: " not in Path(d, "out/p.d.mts").read_text():
            bad += f"the types do not say that this is missing: {why}\n"
    return bad


def from_typescript(d):
    Path(d, "other.ts").write_text("export interface Place { x: number; y: number }\n")
    Path(d, "shapes.ts").write_text(SHAPES)
    Path(d, "uses.lsrr").write_text(USES)
    Path(d, "says.mjs").write_text(SAYS)
    code, said = build("uses.lsrr", "--wasm", "out", cwd=d)
    if code or said:
        return f"records from TypeScript: {said}\n"
    corner = {"x": 1, "y": 2}
    want = json.dumps([[corner] * 3, "5", 3, "Left", 13, 0, 7, "Side Left"], separators=(",", ":")) + "\n"
    bad = "".join(ends(f"records from TypeScript in {x}", x, "says.mjs", cwd=d, want=want) for x in HOSTS)
    for name, why in UNSAID.items():
        Path(d, "one.lsrr").write_text(f"use shapes\npub fn f(x: {name}) -> u32: return 1\n")
        said = build("one.lsrr", "--wasm", "out", cwd=d)[1]
        if f"one.lsrr:2: there is no type {name}{'. shapes.ts has one, but ' * bool(why)}{why}\n" != said:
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
        bad = refused(d) + from_typescript(d) + moved(d) + too_long(d) + all_end(d)
        code, said = build(HERE / "js/kinds.lsrr", "--wasm", d)
        if code or said:
            print(bad, said)
            return 1
        for f in ("table.mjs", "left.mjs", "right.mts"):
            shutil.copy(HERE / "js" / f, d)
        bad += "".join(ends(f"table.mjs in {x}", x, "table.mjs", count, cwd=d) for x in HOSTS)
        bad += ends("left.mjs", "node", "--expose-gc", "left.mjs", cwd=d)
        if tsc := os.environ.get("LASER_TSC") or shutil.which("tsc"):
            bad += ends("the types", tsc, "--strict", "--noUncheckedIndexedAccess", "--noEmit", "--target", "esnext", "--module", "nodenext", "right.mts", cwd=d)
        shop = Path(d, "shop")
        shutil.copytree(R / "examples/js", shop, ignore=shutil.ignore_patterns("out"))
        code, said = build("shop.lsrr", "--wasm", "out", cwd=shop)
        want = (shop / "said.txt").read_text()
        bad += said + "".join(ends(f"examples/js in {x}", x, "main.mjs", cwd=shop, want=want) for x in HOSTS)
        if "bun" in HOSTS:                                  # which also makes one file for a browser
            bad += ends("one file of examples/js", "bun", "build", "main.mjs", "--target", "browser", "--minify", "--outfile", Path(d, "one.mjs"), cwd=shop) or ends("one file of examples/js in node", "node", Path(d, "one.mjs"), cwd=d, want=want)
    print(bad or f"as it should be in {' and '.join(HOSTS)}{', and so are the types' if tsc else ', and nobody has read the types, because there is no tsc'}")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main())
