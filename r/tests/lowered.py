"""Is the core the program that was written? python3 -B tests/lowered.py [HOW MANY] [SEED] [FOLDER]

The checker compares a loop with its blocks, after `lower.py` has brought both into the core. What goes wrong on that way goes wrong for both, so no proof can tell. Here a block is the
body, word for word, and what is asked is whether the library with it does what the library without it does: answers, memory, and where it stops. An agent that looked for
mistakes in here found seven in six minutes, and all of them were of this kind. They are in SEVEN."""
import ctypes
import os
import random
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

LASER = Path(__file__).resolve().parent / "anything.py"
sys.path[:0] = [str(LASER.parent.parent)]
from program import Program

WORDS, BITS = ["u8", "u16", "u32", "u64"], {"u8": 8, "u16": 16, "u32": 32, "u64": 64}
EDGES = [0, 1, 2, 3, 7, 8, 127, 128, 254, 255, 256, 257, 511, 65535, 65536, (1 << 32) - 1, 1 << 32, (1 << 64) - 1]
TOP = """const SMALL = 3
const EDGE = 256
const KEY: u8 = 7
const WIDE = 70000

record Pair:
    lo: u16
    hi: u8
    up: u8

fn wide(x: u8) -> u32:
    return x + EDGE

fn mixed(xs: u32, KEY: u8) -> u32:
    let n = xs >> 1
    return n +% KEY

fn top(a, b: T) -> T:
    if a > b: return a
    return b

fn both(a, b: T) -> T: return a *% 3 +% b

fn far(a: A, b: B) -> bool: return a > 9 and b < 200

fn by_way(a, b: T, how: fn(T, T) -> T) -> T: return how(b, a)

fn less(a, b: u32) -> u32: return a -% b

record Duo[A, B]:
    one: A
    two: B

fn swapped(p: Duo[A, B]) -> Duo[B, A]: return Duo(one: p.two, two: p.one)

fn kind(a: u8, b: u32) -> bool:
    let SMALL: u32 = 9
    return a < SMALL and b > KEY

"""
SEVEN = {                                                   # a program and the numbers that it is called with: `edit` words, others, and the list
    "a word of the caller": ("pub fn f(edit n: u32, xs: u8[]) -> u32:\n    for i in 0..<xs.len:\n        n +%= 1\n        if xs[i] == 0:\n            return n\n    return 99\n", "u8", [0], [7, 7, 7, 0]),
    "a sign": ("pub fn f(edit n: u32, edit xs: i32[]) -> u32:\n    for i in 0..<xs.len:\n        xs[i] = xs[i] >> 1\n    return 0\n", "u32", [0], [(1 << 32) - 8, 6]),
    "a number that is too large": ("const TOP = 256\npub fn f(edit n: u32, xs: u8[]) -> u32:\n    for i in 0..<xs.len:\n        if xs[i] >= TOP:\n            return i\n    return 99\n", "u8", [0], [7, 8]),
    "a name with a type": ("pub fn f(edit n: u32, xs: u8[]) -> u32:\n    var t: u32 = 0\n    for i in 0..<xs.len:\n        let one: u32 = 1\n        t +%= xs[i] + one\n    return t\n", "u8", [0], [255, 1]),
    "an inner loop": ("pub fn f(edit n: u32, xs: u8[]) -> u32:\n    var t: u32 = 0\n    for i in 0..<xs.len:\n        for k in 0..<2:\n            t +%= xs[i] +% k\n    return t\n", "u8", [0], [255, 1]),
    "a hidden constant": ("const KEY = 5\npub fn f(edit KEY: u32, xs: u8[]) -> u32:\n    for i in 0..<xs.len:\n        if xs[i] == KEY:\n            return i\n    return 99\n", "u8", [9], [5, 9]),
    "grown too early": ("pub fn f(edit n: u32, xs: u8[]) -> u32:\n    var t: u32 = 0\n    for i in 0..<xs.len:\n        let x: u32 = ~xs[i]\n        t +%= x\n    return t\n", "u8", [0], [255, 1]),
    "the names of the caller": ("record Span:\n    len: u32\nfn length(xs: Span) -> u32:\n    return xs.len\npub fn f(edit n: u32, xs: u8[]) -> u32:\n    var t: u32 = 0\n    for i in 0..<xs.len:\n        let s = Span(len: 60)\n"
                                "        t +%= length(s)\n    return t\n", "u8", [0], [1, 2, 3]),
    "a word that does not fit": ("pub fn f(edit n: u32, xs: u8[]) -> u32:\n    var t: u32 = 0\n    for i in 0..<xs.len:\n        if xs[i] == 1:\n            t +%= u8(300)\n    return t\n", "u8", [0], [0, 1]),
}


class Make:
    """One loop, at random. Names go to what is known of them: their type, or None for a constant."""

    def __init__(self, r):
        self.r, self.n, self.names, self.lists, self.turn = r, 0, {}, {}, "i"

    def number(self):
        r = self.r
        return r.choice(["SMALL", "EDGE", "KEY", "WIDE", *map(str, EDGES[:14]), "EDGE - 1", "SMALL * 2", "1 << 4"])

    def word(self, deep, want=None):
        """An expression, and nobody here says which type it has."""
        r, names = self.r, [n for n, t in self.names.items() if t in WORDS]
        if deep <= 0 or r.random() < 0.15:
            what = r.random()
            if what < 0.4 and names:
                return r.choice(names)
            if what < 0.75:
                xs = r.choice(list(self.lists))
                return f"{xs}[{self.turn}]" if self.lists[xs] in WORDS else f"{xs}[{self.turn}].{r.choice(('lo', 'hi'))}"
            return r.choice([self.number(), self.turn, f"{r.choice(list(self.lists))}.len"])
        what, a, b = r.random(), lambda: self.word(deep - 1), lambda: self.word(deep - r.randrange(1, 3))
        if what < 0.45:
            return f"({a()} {r.choice(['+%', '-%', '*%', '&', '|', '^', '+%', '+', '-', '*'])} {b()})"
        if what < 0.55:
            return f"(~{a()})" if r.random() < 0.5 else f"({a()} {r.choice(['>>', '<<%'])} {r.choice(['1', 'SMALL', '7', '0'])})"
        if what < 0.7:
            return f"({a()} if {self.truth(deep - 1)} else {b()})"
        if what < 0.8:
            return f"{r.choice(WORDS)}({a()})"
        if what < 0.9:                                      # for many types: what is meant depends on what they are given, and only body.py knows that
            x, y = r.choice([(a(), b()), (f"{r.choice(WORDS)}({a()})",) * 2, (f"xs[{self.turn}]", r.choice([self.number(), f"xs[{self.turn}]", "SMALL"]))])
            return r.choice([f"top({x}, {y})", f"both({x}, {y})", f"{x}.top({y})", f"by_way({x}, {y}, both)", f"by_way({x}, {y}, less)", f"Duo(one: {x}, two: {y}).two", f"swapped(Duo(one: {x}, two: {y})).one", f"swapped(Duo(one: {x}, two: {y})).swapped().one"])
        if what < 0.95:
            return r.choice([lambda: f"wide(u8({a()} & 255))", lambda: f"mixed(u32({a()} & 65535), u8({b()} & 127))", lambda: f"Pair(hi: u8({a()} & 255), lo: 3, up: SMALL).{r.choice(('lo', 'hi'))}"])()
        return f"{a()} & 15"

    def truth(self, deep):
        r = self.r
        flags = [n for n, t in self.names.items() if t == "bool"]
        if deep > 0 and r.random() < 0.3:
            return f"({self.truth(deep - 1)} {r.choice(['and', 'or'])} {self.truth(deep - 1)})"
        if flags and r.random() < 0.2:
            return r.choice(flags)
        if r.random() < 0.08:
            return f"far({self.word(0)}, {self.word(0)})"
        if r.random() < 0.15:
            return f"(not {self.truth(deep - 1)})" if r.random() < 0.5 else f"kind(u8({self.word(0)} & 255), u32({self.word(0)} & 255))"
        return f"({self.word(deep)} {r.choice(['==', '!=', '<', '<=', '>', '>='])} {self.word(deep)})"

    def stmts(self, deep, indent, out):
        r, had, first = self.r, dict(self.names), len(out)
        for _ in range(r.randrange(1, 4)):
            what = r.random()
            changing = [n for n in ("t", "u", "n") if n in self.names]
            if what < 0.35:                                 # a name, that may hide one of the constants
                free = [x for x in ("a", "b", "c", "d", "KEY", "SMALL", "EDGE") if x not in self.names]
                if not free:
                    continue
                n, t = r.choice(free), r.choice([None, *WORDS, "u32", "bool"])
                e = self.truth(1) if t == "bool" else self.word(2)
                out.append(f"{indent}{r.choice(('let', 'let', 'var'))} {n}{f': {t}' if t else ''} = {e}")
                self.names[n] = t or "u32"                  # or another one: that makes no difference here
            elif what < 0.6 and changing:
                n = r.choice(changing)
                out.append(f"{indent}{n} {r.choice(['=', '+%=', '^=', '+=', '|=', '*%=', '-%='])} {self.word(2)}")
            elif what < 0.75:
                op = r.choice(["=", "+%=", "^=", "+=", "&=", ">>=", "<<%="])
                out.append(f"{indent}xs[{self.turn}] {op} {r.choice(('1', 'SMALL')) if op[0] in '<>' else self.word(1)}")
            elif what < 0.85 and deep:
                out.append(f"{indent}if {self.truth(2)}:")
                self.stmts(deep - 1, indent + "    ", out)
                if r.random() < 0.4:
                    out.append(f"{indent}else:")
                    self.stmts(deep - 1, indent + "    ", out)
            elif what < 0.93 and deep and "k" not in self.names:
                out.append(f"{indent}for k in {r.choice(['0', '1'])}..<{r.choice(['2', '3', 'SMALL'])}:")
                self.names["k"] = "u32"
                self.stmts(deep - 1, indent + "    ", out)
                del self.names["k"]
            elif what < 0.97:
                out.append(f"{indent}if {self.truth(1)}:\n{indent}    return {self.word(1)}")
            else:
                out.append(f"{indent}assert {self.truth(1)}")
        if len(out) == first:
            out.append(f"{indent}pass")
        self.names = had

    def function(self, name, t):
        r = self.r
        self.lists = {"xs": t, "ps": "Pair", "ys": "u8"}
        self.names = {"n": "u32", "t": "u32", "u": "u64", **({"SMALL": "u8"} if r.random() < 0.3 else {}), **({"EDGE": "u16"} if r.random() < 0.3 else {})}
        more = "".join(f", {x}: {self.names[x]}" for x in ("SMALL", "EDGE") if x in self.names)
        body = []
        self.stmts(2, "    ", body)
        lines = "\n".join(body)
        return (f"pub fn {name}(edit n: u32, edit xs: {t}[], ys: u8[], ps: Pair[]{more}) -> u64:\n    var t: u32 = 1\n    var u: u64 = 2\n    for i in 0..<xs.len:\n" + "\n".join("    " + x for x in lines.split("\n"))
                + "\n    return u +% t\n", f"\nfast {name} 1:\n{lines}\n", [x for x in ("SMALL", "EDGE") if x in self.names])


def written(path, text):
    path.write_text(text.replace("    ", "\t"))


def built(text, at, name):
    written(at / f"{name}.lsrr", text)
    env = {**os.environ, "LASER_CACHE": str(at / "cache")}
    done = sp.run([sys.executable, "-B", LASER, "build", at / f"{name}.lsrr", "-o", at / f"{name}.dylib"], capture_output=True, text=True, env=env)
    return done.returncode, done.stdout + done.stderr


def wrong_line(path):
    """The line of the first mistake in the function `f…` of this file, or None."""
    g = Program(path)
    for d in list(g.decls.values()):                        # for other types there will be more
        if d[0] == "pub":
            g.function(d)
    return min((e.at & 65535 for e in g.errors), default=None)


def sound(r, name, t, at):
    """A function that compiles. Nobody knows all types beforehand, so lines that are mistakes are taken away until there are none."""
    text, block, more = Make(r).function(name, t)
    head, loop = text.split("    for i in 0..<xs.len:\n")
    loop, end = loop.split("\n    return u")
    lines = loop.split("\n")
    while lines:
        text = f"{head}    for i in 0..<xs.len:\n" + "\n".join(lines) + f"\n    return u{end}"
        written(at / "try.lsrr", TOP + text)
        line = wrong_line(at / "try.lsrr")
        if line is None:
            return text, f"\nfast {name} 1:\n" + "\n".join(x[4:] for x in lines) + "\n", more
        k = line - (TOP + head).count("\n") - 2
        if not 0 <= k < len(lines):
            return None
        deep = lambda x: len(x) - len(x.lstrip())
        j = k + 1
        while j < len(lines) and (deep(lines[j]) > deep(lines[k]) or lines[j].strip() == "else:" and deep(lines[j]) == deep(lines[k])):
            j += 1                                          # with all that is inside
        lines[k:j] = [" " * deep(lines[k]) + "pass"]
    return None


def ran(path, calls):
    """What each call leaves behind, or that it stopped, and what it said. Each is in a process of its own, since a stop ends it."""
    lib, out = ctypes.CDLL(str(path)), []
    for f, t, words, xs, ys, ps, more in calls:
        r, w = os.pipe()
        if not (pid := os.fork()):
            os.dup2(w, 2)
            n, a = ctypes.c_uint32(words[0]), (getattr(ctypes, f"c_uint{BITS[t]}") * max(len(xs), 1))(*xs)
            args = [ctypes.byref(n), a, ctypes.c_size_t(len(xs))]
            if ys is not None:
                args += [(ctypes.c_uint8 * max(len(ys), 1))(*ys), ctypes.c_size_t(len(ys)), (ctypes.c_uint32 * max(len(ps), 1))(*ps), ctypes.c_size_t(len(ps)), *(ctypes.c_uint32(x) for x in more)]
            g = getattr(lib, f)
            g.restype = ctypes.c_uint64 if ys is not None else ctypes.c_uint32
            os.write(w, repr((g(*args), n.value, list(a))).encode())
            os._exit(0)
        os.close(w)
        said = b"".join(iter(lambda: os.read(r, 4096), b"")).decode(errors="replace")
        os.close(r)
        out.append((os.waitpid(pid, 0)[1] == 0, said.replace("shipped.lsrr", "plain.lsrr")))
    return out


def one(seed):
    """A file with a few functions that compile, each with its body as a block of one turn. What ships of it, and where it differs."""
    r, good, tries = random.Random(seed), [], 0
    with tempfile.TemporaryDirectory(prefix="laser-") as d:
        at = Path(d)
        while len(good) < 6 and tries < 80:
            tries += 1
            t = r.choice(["u8", "u8", "u16", "u32", "u64"])
            f = sound(r, f"f{len(good)}", t, at)
            if f and "return" in f[0] and sum(x.strip() != "pass" for x in f[1].split("\n")) > 3:
                good.append((t, *f))
        plain, fast = TOP + "\n".join(f[1] for f in good), "".join(f[2] for f in good)
        for name, text in ("plain", plain), ("shipped", plain + fast):
            code, said = built(text, at, name)
            if code:
                return seed, 0, [f"it doesn't build: {said[-500:]}"], ""
        calls = []
        for i, (t, _, _, more) in enumerate(good):
            for _ in range(12):
                size, edge = r.randrange(9), lambda b: r.choice(EDGES) % (1 << b) if r.random() < 0.6 else r.randrange(1 << b)
                many = size if r.random() < 0.8 else r.randrange(9)
                calls.append((f"f{i}", t, [edge(32)], [edge(BITS[t]) for _ in range(size)], [edge(8) for _ in range(many)], [edge(24) | r.randrange(2) << 24 for _ in range(max(size, many))], [edge(8 if x == "SMALL" else 16) for x in more]))
        a, b = ran(at / "plain.dylib", calls), ran(at / "shipped.dylib", calls)
        stays = {f"f{i}" for i in range(len(good)) if f" f{i}: " in said}
        bad = [f"{c}: plain {x}, shipped {y}\n{good[int(c[0][1:])][1]}" for c, x, y in zip(calls, a, b) if x != y]
        return seed, len(good) - len(stays), bad + [x for x in said.splitlines() if "mistake in the compiler" in x or "Traceback" in x], said


def seven():
    bad = 0
    for what, (text, t, words, xs) in SEVEN.items():
        with tempfile.TemporaryDirectory(prefix="laser-") as d:
            at, body = Path(d), text[text.index("    for i in"):].split("\n")[1:]
            loop = body[:next(i for i, x in enumerate(body) if not x.startswith("        "))]
            block = "\nfast f 1:\n" + "\n".join(x[4:] for x in loop) + "\n"
            codes = [built(text, at, "plain"), built(text + block, at, "shipped")]
            call = [("f", t, words, xs, None, None, None)]
            a, b = (ran(at / f"{n}.dylib", call) if not c[0] else c for n, c in zip(("plain", "shipped"), codes))
            if a != b or codes[0][0]:
                bad += 1
                print(f"{what}: plain {a}, shipped {b}")
    print(f"{len(SEVEN) - bad} of {len(SEVEN)} known ones are right")
    return bad


if __name__ == "__main__":
    __import__("checker").there()
    many, seed = (int(x) for x in (sys.argv[1:3] + ["8", "1"][len(sys.argv[1:3]):]))
    wrong, ships = seven(), 0
    with ProcessPoolExecutor(6) as pool:
        for s, n, bad, said in pool.map(one, range(seed * 1000, seed * 1000 + many)):
            ships += n
            wrong += len(bad) > 0
            if bad:
                print(f"seed {s}: {len(bad)} differ. The first: {bad[0]}", flush=True)
            elif "-v" in sys.argv:
                print(said)
    print(f"{ships} loops with blocks of {many * 6}, {wrong} wrong")
    sys.exit(wrong > 0 or ships < many)
