"""Is each of two comparisons of floats noticed, whatever the other one gives? python3 -B tests/nans.py [--part K/N] [--workers W] [--clang PATH]

All programs with two comparisons that share a number, joined in every way and written in several forms, with NaNs that signal, quiet ones and six other numbers in each place. Halves are floats of 16 bits, which a program only has as bits. Python says what is right. Each
program is built twice: as `build` makes a library, where joins.py looks at what Clang made and may ask for protection, and as C for somebody else, which always has it. Each is asked twice: from C, one call for
each set of numbers, and in a loop of its own, which takes many turns at once. LLP 0068.007.000 says which mistake this is about."""
import ctypes
import functools
import itertools
import os
import random
import re
import struct
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent / "laser.py"
sys.path.append(str(LASER.parent))
from joins import NO_SLP  # noqa: E402
LIB = ".dylib" if sys.platform == "darwin" else ".so"
MANY = 200                                                  # programs in one library, all of one type and one form: one of them that asks for protection gets it for all, and would hide that another one had to ask
OPS = {"<": lambda a, b: a < b, "<=": lambda a, b: a <= b, ">": lambda a, b: a > b, ">=": lambda a, b: a >= b, "==": lambda a, b: a == b, "!=": lambda a, b: a != b}
LANES = dict(zip(OPS, ("lt", "le", "gt", "ge", "eq", "ne")))
FORMS = "plain", "ifs", "lets", "called", "turns", "elements", "worth", "lanes"
WORDS = {"f32": ("f", ctypes.c_uint32, [0x7f800001, 0xffa00000, 0x7fc00000, 0xff800000, 0xbf800000, 0x80000000, 0, 0x3f800000, 0x7f800000]),
         "f64": ("d", ctypes.c_uint64, [0x7ff0000000000001, 0xfff4000000000000, 0x7ff8000000000000, 0xfff0000000000000, 0xbff0000000000000, 1 << 63, 0, 0x3ff0000000000000, 0x7ff0000000000000]),
         "half": ("e", ctypes.c_uint16, [0x7c01, 0xfd00, 0x7e00, 0xfc00, 0xbc00, 0x8000, 0, 0x3c00, 0x7c00])}
SETS = 9 ** 3
ONES = int.from_bytes(b"\1" * SETS, "little")
JOINS = {"{p} or {q}": lambda p, q: p | q, "{p} and {q}": lambda p, q: p & q, "not ({p} or {q})": lambda p, q: (p | q) ^ ONES, "not {p} or {q}": lambda p, q: p ^ ONES | q, "{p} != {q}": lambda p, q: p ^ q}
CALLER = "\n".join(f"void each_{t}(unsigned char (*f)({c}, {c}, {c}), const {c} *a, const {c} *b, const {c} *c, unsigned char *out) {{ for (int i = 0; i < {SETS}; i++) out[i] = f(a[i], b[i], c[i]); }}"
                   for t, c in (("f32", "float"), ("f64", "double"), ("half", "unsigned short")))


def programs():
    """Each with its type, its two comparisons and how they are joined."""
    for t, a, b, c, turn, join, form in itertools.product(WORDS, ("a", "-a"), ("b", "-b"), ("c", "0.0", "1.0"), range(4), JOINS, FORMS):
        for f, g in itertools.product(OPS, OPS):
            if form == "lanes" and join == "{p} != {q}" or form == "elements" and (f != g or turn in (1, 2)):
                continue                                    # masks have no `!=` that means this, and elements are all asked the same
            yield t, (c, f, a) if turn & 1 else (a, f, c), (c, g, b) if turn & 2 else (b, g, c), join, form


def text(n, t, p, q, join, form):
    """A function for one set of numbers, and a loop that asks it for many."""
    half, first, lane = t == "half", p[0], lambda z: f"{t}x4({z})"
    if half:
        lane = lambda z: f"f32x8({z})" if z[-1] == "0" else f"{z[:-1]}of_bits16(u16x8({z[-1]}))"
    given, there = f"a, b, c: {'u16' if half else t}", (p, q)
    if half:
        p, q = ([z if z[-1] in "0<=>" else f"{z[:-1]}of_bits16({z[-1]})" for z in w] for w in there)
    x, y = (" ".join(z) for z in (p, q))
    said, more = join.format(p="p", q="q"), []
    if form == "plain":
        lines = [f"return {join.format(p=f'({x})', q=f'({y})')}"]
    elif form == "ifs":                                     # what is left when the first one doesn't settle it
        lines = {"{p} or {q}": [f"if {x}: return true", f"return {y}"], "{p} and {q}": [f"if not ({x}): return false", f"return {y}"], "not ({p} or {q})": [f"if {x}: return false", f"if {y}: return false", "return true"],
                 "not {p} or {q}": [f"if not ({x}): return true", f"return {y}"], "{p} != {q}": [f"if {x}: return not ({y})", f"return {y}"]}[join]
    elif form == "lets":
        lines = [f"let p = {x}", f"let q = {y}", f"return {said}"]
    elif form == "called":
        more = [f"fn p{n}({given}) -> bool: return {x}", f"fn q{n}({given}) -> bool: return {y}"]
        lines = [f"return {join.format(p=f'p{n}(a, b, c)', q=f'q{n}(a, b, c)')}"]
    elif form == "turns":
        lines = ["var p = false", "var q = false", "for i in 0..<2:", f"\tif i == 0: p = {x}", f"\telse: q = {y}", f"return {said}"]
    elif form == "elements":
        k = 0 if first.endswith("a") else 2
        lines = [f"let xs = [{p[k]}, {q[k]}]", "var some = [false, false]", f"for x, i in xs: some[i] = {'x' if k == 0 else p[0]} {p[1]} {'x' if k else p[2]}", f"return {join.format(p='some[0]', q='some[1]')}"]
    elif form == "worth":                                   # the answer picks a number, and is no `bool` for Clang
        lines = [f"let x = 7.5 if {join.format(p=f'({x})', q=f'({y})')} else 2.5", "return x == 7.5"]
    else:
        p, q = (f"({lane(z[0])}).{LANES[z[1]]}({lane(z[2])})" for z in there)
        lines = [f"return {'not ' * (join[:5] == 'not (')}({'~' * (join[:5] == 'not {')}{p} {'&' if ' and ' in join else '|'} {q}).any()"]
    return "\n".join([*more, f"pub fn one{n}({given}) -> bool:", *("\t" + z for z in lines), f"pub fn go{n}({given}[], edit out: u8[]):", f"\tfor i in 0..<a.len: out[i] = u8(one{n}(a[i], b[i], c[i]))"])


@functools.lru_cache(None)
def numbers(t):
    """All sets of numbers, for C and for Python."""
    f, word, bits = WORDS[t]
    all_ = list(itertools.product(bits, repeat=3))
    a, b, c = ([struct.unpack("<" + f, struct.pack("<" + f.translate({102: 73, 100: 81, 101: 72}), x[k]))[0] for x in all_] for k in range(3))
    return all_, [(word * SETS)(*(x[k] for x in all_)) for k in range(3)], {"a": a, "b": b, "c": c, "-a": [-x for x in a], "-b": [-x for x in b], "0.0": [0.0] * SETS, "1.0": [1.0] * SETS}


@functools.lru_cache(None)
def asked(t, x, op, y):
    """What Python says for all sets: one byte for each."""
    by = numbers(t)[2]
    return int.from_bytes(bytes(map(OPS[op], by[x], by[y])), "little")


def job(what):
    """Build these programs in both ways and ask them. Gives which ones are wrong."""
    some, clang = what
    out = []
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        Path(d, "n.lsr").write_text("\n\n".join(text(n, *x) for n, x in enumerate(some)) + "\n")
        Path(d, "caller.c").write_text(CALLER)
        env, shared = {**os.environ, "LASER_CACHE": str(Path(d, "cache"))}, ["-O3", "-fno-strict-aliasing", "-ffp-contract=off", *NO_SLP, "-shared", "-fPIC", "-w", "-o"]
        for cmd in [["build", "n.lsr", "-o", "shipped" + LIB], ["build", "n.lsr", "-o", "n.c"], [clang, *shared, "given" + LIB, "n.c"], [clang, *shared, "caller" + LIB, "caller.c"]]:
            done = sp.run([sys.executable, "-B", str(LASER), *cmd] if cmd[0] == "build" else cmd, cwd=d, env=env, capture_output=True, text=True)
            if done.returncode:
                return [("it doesn't build", done.stderr[:1500])]
        caller = ctypes.CDLL(str(Path(d, "caller" + LIB)))
        for how in "shipped", "given":
            lib = ctypes.CDLL(str(Path(d, how + LIB)))
            for n, (t, p, q, join, form) in enumerate(some):
                all_, (a, b, c), _ = numbers(t)
                want, one, go, size = JOINS[join](asked(t, *p), asked(t, *q)), (ctypes.c_uint8 * SETS)(), (ctypes.c_uint8 * SETS)(), ctypes.c_size_t(SETS)
                getattr(caller, "each_" + t)(getattr(lib, f"one{n}"), a, b, c, one)
                getattr(lib, f"go{n}")(a, size, b, size, c, size, go, size)
                for where, got in ("called", one), ("in a loop", go):
                    if bad := int.from_bytes(bytes(got), "little") ^ want:
                        bad = [x for x, z in zip(all_, bad.to_bytes(SETS, "little")) if z]
                        out.append((f"{how}, {where}, {form}, {t}: {join.format(p=' '.join(p), q=' '.join(q))}", f"{len(bad)} of {SETS}, first {' '.join(map(hex, bad[0]))}"))
    return out


def unknown(clang):
    """Which of the instructions for a least or largest number does joins.py not find? The assembler writes each form of them with many registers."""
    sys.path.insert(0, str(LASER.parent))
    from joins import THERE
    v, p, out = lambda: random.randrange(32), lambda: random.randrange(8), []
    forms = {f"{f}{q} {t}, {t}, {t}": "" for f in ("fminnm ", "fmaxnm ") for q, t in [("", x + "#") for x in "hsd"]}
    for f, t in itertools.product(("fminnm", "fmaxnm"), "hsd"):
        forms.update({f"{f}p {t}#, v#.2{t}": 0, f"{f}v {t}#, p%, z#.{t}": 0, f"{f} z@.{t}, p%/m, z@.{t}, z#.{t}": 0, f"{f}p z@.{t}, p%/m, z@.{t}, z#.{t}": 0, f"{f} z@.{t}, p%/m, z@.{t}, #0.0": 0, f"{f} z@.{t}, p%/m, z@.{t}, #1.0": 0})
        for n in {"h": (4, 8), "s": (2, 4), "d": (2,)}[t]:
            forms.update({f"{f}{q} v#.{n}{t}, v#.{n}{t}, v#.{n}{t}": 0 for q in ("", "p")}, **({f"{f}v {t}#, v#.{n}{t}": 0} if n > 2 else {}))

    def found(lines):
        done = sp.run([clang, "-target", "arm64-apple-macos15", "-march=armv9-a+sve2+fp16", "-xassembler", "-c", "-", "-o", f"{d}/x.o"], input=".text\n" + "\n".join(lines) + "\n", capture_output=True, text=True)
        return -1 if done.returncode else sum(m.start() % 4 == 0 for m in THERE.finditer(Path(d, "x.o").read_bytes()))
    with tempfile.TemporaryDirectory() as d:
        none = found(["nop"] * 200)
        for form in forms:
            lines = [re.sub("#(?!\\d)", lambda m: str(v()), form.replace("%", str(p())).replace("@", str(v()))) for _ in range(200)]
            if (n := found(lines) - none) != 200:
                out.append((lines[0], n))
    return forms, out


BREAKS = """void abort(void) __attribute__((noreturn, cold));
struct one { unsigned a[1]; };
static unsigned less(unsigned i, unsigned n) { if (__builtin_expect(i >= n, 0)) abort(); return i; }
static unsigned within(unsigned n) {
    struct one out; unsigned short j = 0; unsigned i = 0;
    out.a[0] = 0;
    goto top;
    go:; i++;
    top:; if (!(i < n)) goto done;
    if (j == 0) out.a[less(j, 1)] = 3221225472u - i * 16384u;
    j = (unsigned short)(j + 1u);
    goto go;
    done:; return out.a[0];
}
unsigned again(unsigned n) { return within(n); }
"""
LINKED = """#include <stdbool.h>
#include <string.h>
bool below(double, double, double);
volatile unsigned long long in[3] = {0x7ff0000000000001, 0x3ff0000000000000, 0x4000000000000000};
static double at(int i) { unsigned long long x = in[i]; double a; memcpy(&a, &x, 8); return a; }
int main(void) { return below(at(0), at(1), at(2)) && below(at(1), at(0), at(2)) ? 0 : 1; }
"""


def others():
    """What else may be so when Clang is done with a file: it broke on it, as 21 does with this one, or there is nothing to look at, since the linker makes the instructions."""
    sys.path.insert(0, str(LASER.parent))
    import laser
    out = []
    with tempfile.TemporaryDirectory() as d:
        c, main, a = Path(d, "a.c"), Path(d, "main.c"), Path(d, "a.lsr")
        c.write_text(BREAKS), main.write_text(LINKED), a.write_text("pub fn below(a, b, c: f64) -> bool: return a < c or b < c\n")
        try:
            laser.compile_(["-O3", "-c", "-o", Path(d, "a.o"), c])
        except laser.Mistakes as e:
            out.append(f"what breaks Clang isn't compiled: {e}")
        for how in ("b.o", "b" + LIB):
            done = sp.run([sys.executable, "-B", LASER, "build", a, "-o", Path(d, how), "--flags", "-O3 -flto"], capture_output=True, text=True, env={**os.environ, "LASER_CACHE": d})
            if done.returncode or sp.run(["clang", "-O3", "-flto", "-o", f"{d}/main", main, Path(d, how)], capture_output=True).returncode or sp.run([f"{d}/main"]).returncode:
                out.append(f"{how} with -flto: {done.stderr or 'a NaN that signals goes unnoticed'}")
    return out


def main(args):
    value = lambda name, other: args[args.index(name) + 1] if name in args else other
    k, n = map(int, value("--part", "0/1").split("/"))
    kinds, wrong = {}, 0
    for i, x in sorted(enumerate(programs()), key=lambda x: x[0] * 2654435761 % (1 << 32)):
        kinds.setdefault((x[0], x[-1]), []).append(x)
    mine = [xs[i:i + MANY] for xs in kinds.values() for i in range(0, len(xs), MANY)][k::n]
    with ProcessPoolExecutor(int(value("--workers", "4"))) as pool:
        for bad in pool.map(job, [(some, value("--clang", "clang")) for some in mine]):
            wrong += len(bad)
            for name, how in bad[:3]:
                print(f"{name}: {how}", flush=True)
    forms, missed = unknown(value("--clang", "clang"))
    for line, n in missed:
        print(f"joins.py finds {n} of 200 like `{line}`")
    for line in (more := others()):
        print(line)
    print(f"{len(forms)} forms of the instructions. {sum(map(len, mine)):,} programs in two builds, called and in a loop, {SETS} sets of numbers each: {wrong:,} wrong")
    return bool(wrong or missed or more)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
