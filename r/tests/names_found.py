"""Names in several files, where a program changes and where somebody asks about one: LLP 0068.027.001. Nearly all of it was found by two attackers. After each change in CHANGES a build that has
kept something does what one does that knows nothing. In ASKED a command says this, and in SEEN a header or a module has this in it. namesakes.py has what names mean."""
import os
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from namesakes import files

LASER = Path(__file__).resolve().parent.parent / "laser.py"
# A program, and the files that are others afterwards. Then comes what both ways have to say, or "" if it is right.
CHANGES = {
    "a record goes to another file, and `x.f()` with it": ("""main: use base, one
pub fn go(x: u32) -> u32:
	let r = R(a: x)
	return r.sum()
law right(x: u32): assert go(x) == x
base:
record R: a: u32
fn sum(r: R) -> u32: return r.a
one:
const NOTHING = 0
fn sum(r: R) -> u32: return r.a +% 100""", """base:
fn sum(r: R) -> u32: return r.a
one:
record R: a: u32
fn sum(r: R) -> u32: return r.a +% 100
main: use base, one
pub fn go(x: u32) -> u32:
	let r = R(a: x)
	return r.sum()
law right(x: u32): assert go(x) == x +% 100""", ""),
    "a record for many types that can't mean a type any more": ("""main: use core, base
pub fn go(x: u32) -> u32: return Box[u32](part: x, other: 1).part
law right(x: u32): assert go(x) == x
core: use base, other
record Box[T]: part: T, other: Word
base:
type Word = u32
other:
const NOTHING = 0""", """core: use other
record Box[T]: part: T, other: Word""", "Word is at base.lsr:1"),
    "a letter that is a type now": ("""main: use core
pub fn go(x: u32) -> u32: return x
law right(x: u32): assert go(x) == x
core: use other
fn same(x: T) -> T: return copy(x)
other:
const NOTHING = 0""", """core: use other, tee
fn same(x: T) -> T: return copy(x)
tee:
record T: a: u32
fn odd(x: u32) -> u32: return x""", "core.lsr"),
    "a function called T is no type": ("""main: use one, two
pub fn go(x: u32) -> u32: return first(x)
law right(x: u32): assert go(x) == x
one: use two
fn pick(x: T) -> T: return copy(x)
fn first(x: u32) -> u32: return pick(x)
two:
fn second(x: u32) -> u32: return x""", """two:
fn T(x: u32) -> u32: return x
fn second(x: u32) -> u32: return x""", ""),
    "what a file is given can't be meant any more": ("""main: use base
use part as p with N = MOST
pub fn go(x: u32) -> u32: return p_first(x)
law right(x: u32): assert go(x) == x +% 3
base:
const MOST = 3
part:
fn first(x: u32) -> u32: return x +% N""", """main: use other
use part as p with N = MOST
pub fn go(x: u32) -> u32: return p_first(x)
law right(x: u32): assert go(x) == x +% 3
other: use base
const NOTHING = 0""", "MOST is at base.lsr:1"),
    "a mistake behind `open`": ("""main: use core
const LIMIT = 9
pub fn go() -> u32: return most()
law right(): assert go() == 9
core:
open LIMIT
fn most() -> u32: return LIMIT""", """core:
open LIMIT
cosnt LIMIT = 4
fn most() -> u32: return LIMIT""", "expected a declaration, found 'cosnt'"),
    "a mistake behind something that nobody uses": ("""main:
const A = 1
pub fn go() -> u32: return 1
law right(): assert go() == 1""", """main:
const A = 1
cosnt B = 2
pub fn go() -> u32: return 1
law right(): assert go() == 1""", "expected"),
    "a function that is new in its file could take the place of another": ("""main: use one, two
pub fn go(x: u32) -> u32: return first(x)
law right(x: u32): assert go(x) == x +% 1
one: use two
fn first(x: u32) -> u32: return clamp(x)
two:
fn clamp(x: u32) -> u32: return x +% 1""", """one: use two
fn first(x: u32) -> u32: return clamp(x)
fn clamp(x: u32) -> u32: return x +% 1""", "one.lsr:3: clamp is at two.lsr:1 too, which this file uses, and the same words could mean either"),
    "what C calls to end a record, where another one is ended too": ("""main: use one, two as t
record Out: text: u8[+]
record Doc: text: u8[+]
pub fn write(edit out: Out): out.text.add(1)
pub fn fill(edit d: Doc): d.text.add(1)
pub fn empty(edit out: Out): out = Out()
law right(): assert true
one:
const NOTHING = 0
two:
const NOTHING = 0""", """two:
const NOTHING = 0
record Doc: text: u8[+]""", ""),
    "a file that is far has a name of the language": ("""main: use one, two
pub fn go(x: u32) -> u32: return first(x) +% second(x)
law right(x: u32): assert go(x) == (x if x > 9 else 9) +% x
one:
fn first(x: u32) -> u32: return max(x, 9)
two:
fn second(x: u32) -> u32: return x""", """two:
fn max(a, b, c: u32) -> u32: return a
fn second(x: u32) -> u32: return max(x, 9, 0)""", "two.lsr:1: in this file max means this one from now on, and not the one of the language"),
    "somebody else begins to use the library": ("""main: use ring, log
pub fn go(x: u32) -> u32: return after(x)
fn next(x: u32) -> u32: return x +% 5
law right(x: u32): assert go(x) == x +% 5
ring:
fn after(x: u32) -> u32: return next(x)
log:
const NOTHING = 0""", """log: use map
const NOTHING = 0""", ""),
    "a name that only one other file had": ("""main: use one, two
pub fn go(x: u32) -> u32: return first(x)
law right(x: u32): assert go(x) >= x or x > 9
one:
fn first(x: u32) -> u32: return clamp(x)
two:
fn clamp(x: u32) -> u32: return x +% 5""", """one:
fn first(x: u32) -> u32: return clamp(x)
fn clamp(x: u32) -> u32: return x +% 50""", "one.lsr:2: in this file clamp means this one from now on, and not two.lsr:1"),
}
STEPS = "main: use one, two\npub fn go(x: u32) -> u32: return first(x) +% second(x)\none:\npub fn step(x: u32) -> u32: return x +% 1\nfn first(x: u32) -> u32: return step(x)\n" \
    "two:\nfn step(x: u32) -> u32: return x +% 2\nfn second(x: u32) -> u32: return step(x)"
FAILS = STEPS.replace("return x +% 1\n", "return x + 1\n")
LEAVE = "main: use mid\nfn leave(x: u32) -> u32: return x +% {}\npub fn go(x: u32) -> u32: return leave(x) +% third(x)\nmid: use b\nfn third(x: u32) -> u32: return other(x)\nb:\nfn leave(x: u32) -> u32: return 5\nfn other(x: u32) -> u32: return leave(x)"
ALONE = "main:\nfn leave(x: u32) -> u32: return x +% 1\npub fn go(x: u32) -> u32: return leave(x)"
PICK = "main: use one, two\npub fn go(x: u32) -> u32: return first(x) +% second(x)\none:\nfn pick(x: T) -> T: return copy(x)\nfn first(x: u32) -> u32: return pick(x)\n" \
    "two:\nfn pick(x: T) -> T: return copy(x)\nfn second(x: u32) -> u32: return pick(x)"
FAST = "main: use one, two\npub fn go(x: u32) -> u32: return first(x) +% second(x)\nlaw scene(x: u32): assert go(x) == go(x)\none:\nfn step(x: u32) -> u32: return x *% 2\nfast step: return x +% x\n" \
    "fn first(x: u32) -> u32: return step(x)\ntwo:\nfn step(x: u32) -> u32: return x\nfn second(x: u32) -> u32: return step(x)"
SETS = "main: use map\nfn set(x: u32) -> u32: return x + x\npub fn go(x: u32) -> u32:\n\tvar m: Map[u32, u32]\n\tm.set(1, x)\n\treturn set(x)\nlaw scene(x: u32): assert go(x >> 1) == x >> 1 << 1"
GETS = SETS.replace("fn set", "fn get").replace("return set(x)", "return get(x)")
WRONG_WAY = "main: use two\nsum Fault: Bad = 7, Worse = 9\nfn at(x: u32) -> u32 or Fault:\n\tfails u32(result) == 7\n\tif x > 5: return Fault.Worse\n\treturn x\nlaw right(x: u32): assert fine(at(x)) == (x <= 5)\n" \
    "two: use three as t\nconst result = 7\nthree:\nconst result = 8"
ROOM = "main: use one\npub fn go(x: u32) -> u32: return x\nfn main() -> u32:\n\tvar xs: u32[8000]\n\tfor i in 0..<8000: xs[i] = i ^ 5\n\treturn slow(xs)\nfn slow(xs: u32[]) -> u32:\n\tships\n\treturn xs.len\none:\nfn main() -> u32: return 4"
ITER = "main: use iter, two\npub fn go(x: u32) -> u32: return leave(x) +% other(x)\niter:\nrecord Row: a: u32\nfn leave(x: u32) -> u32: return made(x).a +% {}\nfn made(x: u32) -> Row: return Row(a: x)\ntwo:\nrecord Row: b: u32\n" \
    "fn other(x: u32) -> u32: return Row(b: x).b"
# A program, the one before it if there is one, what somebody asks, how that ends, and what it says and doesn't say.
LOW = "main:\nconst LOW = {}\npub fn go(x: u32) -> u32:\n\tmatch x:\n\t\tLOW: return 10\n\t\t_: return 0"
MOVED = "main: use one, two\none:\n{}fn leave(x: u32) -> u32: return x +% 1\ntwo:\n{}fn leave(x: u32) -> u32: return x +% {}"
ASKED = [
    (LOW.format(2), LOW.format(1), "ask main.lsr --old old/main.lsr --seconds 0.05", 1, ["go_as_before: the assert is false"], []),
    (MOVED.format("", "pub ", 1), MOVED.format("pub ", "", 2), "ask main.lsr --old old/main.lsr --seconds 0.05", 1, ["\nleave_as_before: the assert is false"], []),
    (STEPS.replace("use one, two", "use one, two, three") + "\nthree:\nlaw same(x: u32): assert old.step(x) == x +% 1", STEPS, "ask main.lsr same --old old/main.lsr --seconds 0.05", 2,
     ["three.lsr:1: before there were several, step and two.step"], []),
    (FAILS, None, "stops main.lsr step", 1, ["one.lsr:1 step: ", "of 2 functions"], []),
    (FAILS, None, "stops main.lsr one.step", 1, ["one.lsr:1 step: "], ["two"]),
    (FAILS, None, "stops main.lsr two.step", 0, [], ["one.lsr"]),
    (FAILS, None, "ask main.lsr one.step_never_stops --seconds 0.05", 1, ["step_never_stops: the result does not fit, one.lsr:1"], []),
    (PICK, None, "stops main.lsr pick", 0, ["2 of 2"], []),
    (PICK, None, "show main.lsr one.pick", None, [], ["two.pick"]),
    (LEAVE.format(2), LEAVE.format(1), "ask main.lsr leave_as_before --old old/main.lsr --seconds 0.05", 1, ["main.leave_as_before: ", "b.leave_as_before: "], []),
    (LEAVE.format(2), ALONE, "ask main.lsr leave_as_before --old old/main.lsr --seconds 0.05", 1, ["main.leave_as_before: ", "b.leave: not compared, because the version before has none"], []),
    (LEAVE.format(2), {"before.lsr": ALONE}, "ask main.lsr leave_as_before --old old/before.lsr --seconds 0.05", 1, ["main.leave_as_before: "], []),
    (LEAVE.format(2).replace("fn leave(x: u32) -> u32: return x", "pub fn leave(x: u32) -> u32: return x"), LEAVE.format(1), "ask main.lsr leave_as_before --old old/main.lsr --seconds 0.05", 1,
     ["\nleave_as_before: "], ["not compared"]),
    ("main: use c\npub fn go(x: u32) -> u32: return leave(x)\nc:\nfn leave(x: u32) -> u32: return x +% 2", ALONE, "ask main.lsr leave_as_before --old old/main.lsr --seconds 0.05", 1, ["leave_as_before: "], []),
    (STEPS.replace("+% 2\n", "+% 2\nlaw same(x: u32): assert step(x) == old.step(x)\n"), STEPS, "ask main.lsr same --old old/main.lsr --seconds 0.05", 0, ["same: "], []),
    ("main: use one\nfn main() -> u32: return 3\none:\nfn main() -> u32: return 4", None, "run main.lsr", 3, [], []),
    (FAST, None, "same main.lsr step", 1, ["one.step: not shown", "0 of 1"], []),
    (FAST, None, "same main.lsr one.step", 1, ["one.step: not shown"], []),
    (FAST, None, "same main.lsr two.step", 2, ["there is no fast body for two.step"], []),
    (FAST, FAST, "time main.lsr step scene --old old/main.lsr", 2, ["there are several, so say which: one.step, two.step"], []),
    (FAST, None, "ask main.lsr one.step_fast_as_plain --seconds 0.05", 0, ["one.step_fast_as_plain: "], []),
    ("main: use one\nlaw fair(x: u32): assert first(x) == x\none:\nfn first(x: u32) -> u32: return x\nlaw fair(x: u32): assert first(x) == x", None, "stops main.lsr one.fair", 0, ["one.fair"], ["main.fair"]),
    (SETS, None, "stops main.lsr set", 1, ["main.lsr:2 set: 1 of 2 checks may fail"], []),
    (SETS, None, "stops main.lsr main.set", 1, ["main.lsr:2 set: 1 of 2 checks may fail", "0 of 1 functions"], []),
    (SETS, None, "stops main.lsr map.set", 0, ["1 of 1 functions"], []),
    (SETS, None, "show main.lsr main.set", None, [], ["set[u32, u32]"]),
    (SETS, SETS, "time main.lsr set scene --old old/main.lsr", 2, ["there are several, so say which: main.set, map.set"], []),
    (WRONG_WAY, None, "ask main.lsr right --seconds 0.05", 1, ["this is not so when it fails, main.lsr:4"], []),
    (WRONG_WAY, None, "stops main.lsr at", 1, ["main.lsr:4: this is not so when it fails"], []),
    (GETS, None, "stops main.lsr get", 1, ["main.lsr:2 get: 1 of 2 checks may fail"], []),
    (ROOM, None, "stops main.lsr", 0, ["Stack: at most 32 KB"], []),
    (ITER.format(1).replace("record Row: a", "fn iter(x: u32) -> u32: return x\nrecord Row: a"), ITER.format(2), "ask main.lsr leave_as_before made_as_before --old old/main.lsr --seconds 0.05", 1,
     ["\nleave_as_before: "], ["not compared"]),
]
FAULTS = """main: use two
sum Fault: Empty
record Words: a, b: u64
const MOST: u32 = 5
pub fn pick(w: Words, step: u32) -> u32 or Fault:
	if step == 0: return Fault.Empty
	return second(step) +% u32(w.a % 7) +% MOST
fn step(x: u32) -> u32: return x
two: use three
fn second(x: u32) -> u32: return third(x)
three:
sum Fault: Full
record Words: c: u32
const MOST = 6
fn step(x: u32) -> u32: return x
fn third(x: u32) -> u32: return step(x) +% Words(c: MOST).c - MOST"""
SEEN = [
    (FAULTS.replace("-> u32 or Fault", "-> u32").replace("return Fault.Empty", "return 0"), "build main.lsr -o out.h --names S", "out.h", ["SWords;", "SMOST = 5", "uint32_t step)"]),
    (LOW.format(7), "build main.lsr -o out.h", "out.h", ["LOW = 7"]),
    ("main: use a as m\nconst LOW: u32 = 2\nrecord Point: y: u64\npub fn b(p: Point) -> u64: return p.y +% u64(LOW)\na:\nconst LOW: u32 = 1\nrecord Point: x: u32\npub fn a(p: Point) -> u32: return p.x +% LOW", "build main.lsr -o out.h --names S_", "out.h",
     ["} S_Point;", "S_LOW = 2", "} S_xa__Point;", "S_xa__LOW = 1"]),
    ("main: use a\npub fn go(x: u32) -> u32:\n\tvar xs: u32[+]\n\txs.add(x)\n\treturn xs.len\na: use b as i\nconst add = 1\nb:\nconst add = 2", "build main.lsr -o out.h", "out.h", ["go("]),
    (FAULTS, "build main.lsr --js -o out.mjs", "out.d.mts", ["Fault", "Words", "step: number"]),
    (FAULTS, "build main.lsr --wasm out", "out/main.mjs", ["Fault"]),
    (FAULTS.replace("-> u32 or Fault", "-> u32").replace("return Fault.Empty", "return 0"), "build main.lsr -o out.h", "out.h", ["Words;", "MOST = 5", "uint32_t step)"]),
    (FAULTS.replace("-> u32 or Fault", "-> u32").replace("return Fault.Empty", "return 0"), "build main.lsr -o out.rs", "out.rs", ["pub struct Words", "pub const MOST: u32 = 5", "step: u32"]),
]


def put(folder, program, into=""):
    for n, text in files(program).items():
        Path(folder, into).mkdir(exist_ok=True)
        Path(folder, into, n + ".lsr").write_text(text)


def laser(folder, *args, cache="cache"):
    got = sp.run([sys.executable, "-B", LASER, *args], cwd=folder, stdin=sp.DEVNULL, capture_output=True, text=True, env=dict(os.environ, LASER_CACHE=str(Path(folder, cache))))
    return got.returncode, got.stdout + got.stderr


def change(name):
    first, then, says = CHANGES[name]
    bad = ""
    with tempfile.TemporaryDirectory() as d:
        put(d, first)
        for what in ("build", "main.lsr", "-o", "a.c"), ("ask", "main.lsr", "right", "--seconds", "0.02"):
            if (got := laser(d, *what))[0]:
                bad += f"{name}: at first {what[0]} ended with {got[0]}: {got[1][-300:]}\n"
        put(d, then)
        told = ""
        for what in ("build", "main.lsr", "-o", "b.c"), ("ask", "main.lsr", "right", "--seconds", "0.02"):
            texts = []
            for cache in "cache", "new_" + what[0]:
                Path(d, "b.c").unlink(missing_ok=True)
                texts.append((*laser(d, *what, cache=cache), Path(d, "b.c").read_text() if Path(d, "b.c").exists() else ""))
            (kept, said, c), (clean, said2, c2) = texts
            told += said
            if kept != clean or c != c2 or bool(clean) != (says != "" and "from now on" not in says):
                bad += f"{name}: {what[0]} ended with {kept}, and one that knows nothing with {clean}: {said[-300:]} / {said2[-300:]}\n"
        if says not in told or told.count("from now on") != says.count("from now on"):
            bad += f"{name}: this doesn't say {says}: {told[-500:]}\n"
    return bad


def asked(x):
    program, old, what, code, says, never = x
    with tempfile.TemporaryDirectory() as d:
        put(d, program)
        for n, text in ({"main.lsr": old} if isinstance(old, str) else old or {}).items():
            put(d, text, "old")
            if n != "main.lsr":
                Path(d, "old/main.lsr").rename(Path(d, "old", n))
        got, text = laser(d, *what.split())
        text = "\n" + text
    if (code is None or got == code) and all(s in text for s in says) and not any(s in text for s in never) and "Traceback" not in text and "__" not in re.sub(r"[\w./]*__from\w*", "", text if what[:4] != "show" else ""):
        return ""
    return f"{what}: ended with {got} and said {text[-700:]}\n"


def seen(x):
    program, what, file, says = x
    with tempfile.TemporaryDirectory() as d:
        put(d, program)
        got, text = laser(d, *what.split())
        text = Path(d, file).read_text() if not got else text
        wrong = "".join(sp.run(["clang", "-fsyntax-only", "-w", *how, Path(d, file)], capture_output=True, text=True).stderr for how in (["-xc"], ["-xc++", "-std=c++20"])) if not got and file.endswith(".h") else ""
    missing = [s for s in says if s not in text]
    return f"{file} of {what}: {missing} is not in {text[:900]}\n{wrong}" if got or missing or "error" in wrong or re.search(r"\b(?:main|three)__", text) else ""


KINDS = {"u32": "u32", "f64": "f64", "i32": "i32", "bool": "bool", "u32[]": "u32", "u32[+]": "u32", "u32[4]": "u32", "text": "u8", "u32x4": "u32x4", "f64x2": "f64x2", "R": "u32", "Q": "u32", "S": "S", "Luck": "u32", "R[]": "R"}


def language(_):
    """What the language takes, by asking the compiler: a declaration that takes the same may not count as something that nobody can mix up with it, or it is asked about where it is called."""
    sys.path.insert(0, str(LASER.parent))
    from anything import anything
    from body import OWN
    from naming import ANY, TYPES, Unit, could_be
    from program import Program
    OWN = {w: n for w, n in OWN.items() if w[0] != " "}      # nobody can write that one
    anything()                                              # nobody uses what these calls give
    kinds = {"R": "struct", "Q": "struct", "S": "enum"}.get
    text, tried = "record R: a, b: u32\nrecord Q: xs: u32[+]\nsum S: A, B\n", {}        # by the line
    for w, n in OWN.items():
        for t, other in KINDS.items():
            for mode in ("", "edit ") if n and t != "text" else ("",) if n else ():
                for more in dict.fromkeys([t, "u32", other]) if n > 1 else [""]:
                    takes = f"{mode}a: {t}" + "".join(f", {x}: {more}" for x in "bcd"[:n - 1])
                    call = f"{w}({mode}a{''.join(f', {x}' for x in 'bcd'[:n - 1])})"
                    text += f"fn p{len(tried)}({takes}):\n\t{f'if {call}: return' if w == 'guess' else call}\n"
                    tried[text.count("\n")] = w, t, takes
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "main.lsr")
        path.write_text(text)
        g = Program(path)
        for x in g.fns("fn", "pub"):
            g.function(x)
        no = {int(g.where(e.at).split(":")[1]) for e in g.errors}
    taken = [x for i, x in tried.items() if i not in no]
    bad = [f"{w} takes {takes}, and one that takes the same is no longer refused\n" for w, t, takes in taken
           if not could_be(w, Unit(path, "", "main.lsr", f"fn {w}({takes}): pass\n", False).takes(w, kinds), kinds) and not (w in ANY and t in "RQS")]
    few = sorted({w for w, n in OWN.items() if n and w not in TYPES} - {w for w, _, _ in taken})
    return "".join(bad) + (f"nothing here is taken by {', '.join(few)}\n" if set(few) - {"fine", "old", "fused", "same_items", "bits16", "of_bits16", "offset_of", "overread"} - {w for w in few if w[:3] in ("aes", "sha")} else "")


def main():
    part, of = [int(x) for x in sys.argv[1:3]] or (0, 1)
    todo = [*((change, n) for n in CHANGES), *((asked, x) for x in ASKED), *((seen, x) for x in SEEN), (language, None)][part::of]
    with ThreadPoolExecutor(int(os.environ.get("JOBS", 6))) as pool:
        bad = [*pool.map(lambda x: x[0](x[1]), todo)]
    print("".join(bad), end="")
    print(f"{sum(not x for x in bad)} of {len(bad)} are right")
    return any(bad)


if __name__ == "__main__":
    sys.exit(main())
