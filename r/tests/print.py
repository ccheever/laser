"""Does the C from `blocks/Blocks/Print.lean` do what the core says? Random loops with random blocks, right or wrong, from states with edge values.

python3 -B tests/print.py [SEED] [LOOPS], or `--plant [WORD …]` to see that it finds mistakes in the C. Lean runs the meaning itself, and Clang the C: once with its checks for undefined behavior, and once as it ships."""
import random, re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent.parent
TOOL = HERE / "blocks/.lake/build/bin/blocks"
sys.path.append(str(HERE))
from joins import NO_SLP  # noqa: E402
WORDS, ODD, STATES = (8, 16, 32, 64), (1, 3, 8, 16, 24, 32, 40, 64), 24
HEAD = 'static const char *kinds[1], *files[1];\n#define SHIP\n#include "rt.h"\n#include "blocks.h"\n#define N(a) (sizeof (a) / sizeof *(a))\n'


class Make:
    """One random loop as text."""

    def __init__(self, r):
        self.r = r
        self.vars, self.mems = [r.choice(ODD) for _ in range(r.randrange(1, 5))], [r.choice(WORDS) for _ in range(r.randrange(1, 4))]
        self.gives, self.tmps = r.choice(ODD), []
        self.first = r.choice((0, 0, 1, 3))
        self.single = {}                                    # the compiler's own block needs one store for a piece
        self.body = self.steps(False)
        self.parts = []
        for k in sorted(r.sample((1, 2, 4, 5, 8, 16), r.randrange(4)), reverse=True):
            self.parts.append((k, self.steps(True) if r.random() < .6 else None))
        self.early = r.random() < .5

    def edge(self, w):
        r = self.r
        return r.choice((0, 1, (1 << w) - 1, 1 << w - 1, (1 << w - 1) - 1, r.getrandbits(w), r.getrandbits(w), r.getrandbits(min(w, 4)))) & (1 << w) - 1

    def turned(self, w, n):
        return [k for k, (tw, tn) in enumerate(self.tmps) if (tw, tn) == (w, n) and k in self.here]

    def one(self, w, d):
        """A word of `w` bits."""
        r, e = self.r, lambda v, d=d: self.one(v, d - 1)
        old = self.turned(w, 1)
        some = [f"lit {w} {self.edge(w)}"] + [f"var {x}" for x, v in enumerate(self.vars) if v == w] + [f"tmp {k}" for k in r.sample(old, min(2, len(old)))]
        some += ["turn"] * (w == 64) + [f"len {r.randrange(len(self.mems))}"] * (w == 64)
        if d <= 0:
            return r.choice(some[-3:])
        kind = r.randrange(12)
        if kind < 4:
            return f"{r.choice(('add', 'sub', 'mul', 'and', 'or', 'xor'))} {e(w)} {e(w)}"
        if kind == 4:
            return f"pick {e(1)} {e(w)} {e(w)}"
        if kind < 7:
            v = r.choice(ODD + (128,) * (w <= 64))
            return f"cut {r.choice((0, 0, v // 2, r.randrange(v + 2)))} {w} {e(v)}"
        if kind == 7 and w > 1:
            v = w // 2 if r.random() < .6 else r.randrange(1, w)
            return f"cat {e(v)} {e(w - v)}"
        if kind < 10 and w > 1 and self.wide:
            n = r.choice((1, 2, 4, 8, 16))
            if r.random() < .5:
                v = r.choice(WORDS)
                some = f"xor lit 1 {int(r.random() < .8)} eq {self.many(v, n, d - 1)} lit {v} {r.choice((0, 0, 0, 1))}"
                return f"first {n} {w} {some if r.random() < .5 else self.many(1, n, d - 1)}"
            if w in WORDS:
                v = r.choice([8] + [v for v in WORDS if v <= w])
                return f"sum {n} " + (self.many(w, n, d - 1) if v == w else f"cut 0 {w} {self.many(v, n, d - 1)}")
        if self.wide and w in WORDS and kind == 10:
            n = r.choice((2, 4, 8, 16))
            return f"mix {n} 1 {r.randrange(2 * n)} {self.many(w, n, d - 1)} {self.many(w, n, d - 1)}"
        if w == 1:
            v = r.choice(ODD)
            if self.wide and kind > 9:
                n = r.choice((1, 2, 4, 8, 16))
                if r.random() < .5:                         # the C has a shorter way for this one
                    v = r.choice(WORDS)
                    return f"any {n} xor lit 1 {int(r.random() < .8)} eq {self.many(v, n, d - 1)} lit {v} {r.choice((0, 0, 0, 1))}"
                return f"any {n} {self.many(1, n, d - 1)}"
            return f"{r.choice(('eq', 'lt'))} {e(v)} {e(v)}"
        return r.choice(some)

    def many(self, w, n, d):
        """`n` lanes of `w` bits. A bit is a mask in C."""
        if n == 1:
            return self.one(w, d)
        r, e = self.r, lambda v, m, d=d: self.many(v, m, d - 1)
        old = self.turned(w, n)
        some = [f"lit {w} {self.edge(w)}"] + [f"tmp {k}" for k in r.sample(old, min(2, len(old)))]
        others = [k for k in sorted(self.here) if self.tmps[k][0] in WORDS and self.tmps[k][1] > 1]
        if others and w > 1:                                # lanes of another vector, so that they differ
            k = r.choice(others)
            v, m = self.tmps[k]
            x = f"mix {m} {n} {' '.join(str(r.randrange(2 * m)) for _ in range(n))} tmp {k} tmp {k}"
            some += [x if v == w else f"cut {r.choice((0, 0, v // 2))} {w} {x}"]
        if d <= 0:
            return r.choice(some[-2:])
        if w == 1:
            kind = r.randrange(6)
            if kind < 2:
                return f"{r.choice(('and', 'or', 'xor', 'add', 'sub', 'mul'))} {e(1, n)} {e(1, n)}"
            if kind == 2:
                return f"pick {e(1, n)} {e(1, n)} {e(1, n)}"
            v = r.choice(WORDS + (1,)) if r.random() < .3 else r.choice(WORDS)
            return f"{r.choice(('eq', 'lt'))} {e(v, n)} {e(v, n)}"
        kind = r.randrange(13)
        if kind < 3:
            return f"{r.choice(('add', 'sub', 'mul', 'and', 'or', 'xor'))} {e(w, n)} {e(w, n)}"
        if kind in (3, 12):
            return f"pick {e(1, n)} {e(w, n)} {e(w, n)}"
        if kind < 6:
            v = r.choice(WORDS)
            return f"cut {r.choice((0, 0, v // 2, r.randrange(v + 2)))} {w} {e(v, n)}"
        if kind == 6 and w > 8 and n <= 32:
            return f"join {e(w // 2, 2 * n)}"
        if kind == 7 and w < 64:
            return f"half {w} {e(2 * w, n // 2)}"
        if kind == 8 and w > 8:
            return f"cat {e(w // 2, n)} {e(w // 2, n)}"
        if kind == 9:
            k = r.choice((2, 4, 8, 16))
            return f"mix {k} {n} {' '.join(str(r.randrange(2 * k)) for _ in range(n))} {e(w, k)} {e(w, k)}"
        if kind == 10:
            x = self.one(w, d - 1)
            return f"mix 1 {n} {'0 ' * n}{x} {x}"
        return r.choice(some)

    def on(self):
        return "lit 1 1" if self.r.random() < .6 else self.one(1, 1)

    def steps(self, block):
        """A plain turn, or a block, which has vectors."""
        r, out = self.r, []
        self.here, self.wide = set(), block
        stored = set()
        for _ in range(r.randrange(1, 9)):
            kind, n = r.randrange(10), r.choice((1, 2, 4, 8, 16)) if block else 1
            p = r.randrange(len(self.mems))
            off = r.choice((0, 0, 0, 1, 2))
            if kind < 3:
                w = r.choice(ODD if n == 1 else WORDS + (1,))
                out.append(f"tmp {len(self.tmps)} {n} {self.many(w, n, 3)}")
                self.tmps.append((w, n))
            elif kind < 6:
                out.append(f"load {self.on()} {r.randrange(50)} {len(self.tmps)} {n} {p} {off}")
                self.tmps.append((self.mems[p], n))
            elif kind == 6:
                c = self.one(1, 2)
                out.append(f"need {self.on()} {r.randrange(50)} {c if r.random() < .3 else f'or lt cut 0 8 turn lit 8 {r.randrange(40)} {c}'}")
            elif kind == 7 and self.vars:
                x = r.randrange(len(self.vars))
                out.append(f"set {self.on()} {x} {self.one(self.vars[x], 2)}")
            elif kind == 8 and (block or p not in stored):
                stored.add(p)
                out.append(f"tmp {len(self.tmps)} {n} {self.many(self.mems[p], n, 2)}")     # as `lower.py` does it. Lean works it out only once then
                self.tmps.append((self.mems[p], n))
                out.append(f"store {self.on()} {r.randrange(50)} {p} {n} {off} tmp {len(self.tmps) - 1}")
            elif r.random() < .3:
                out.append(f"ret {self.one(1, 2)} {self.one(self.gives, 1)}")
            self.here = {*self.here, len(self.tmps) - 1} if self.tmps and out and out[-1].split()[0] in ("tmp", "load") else self.here
        # What was worked out goes into a variable, or a mistake there would never show.
        for k in r.sample(sorted(self.here), min(len(self.here), 4)):
            (w, n), x = self.tmps[k], r.randrange(len(self.vars))
            v = self.vars[x]
            if n == 1:
                e = f"cut 0 {v} tmp {k}"
            elif w == 1:
                e = f"first {n} {v} tmp {k}"
            elif w <= v and v in WORDS:
                e = f"sum {n} {f'cut 0 {v} ' * (w < v)}tmp {k}"
            else:
                e = f"cut 0 {v} mix {n} 1 {r.randrange(2 * n)} tmp {k} tmp {k}"
            out.append(f"set lit 1 1 {x} {'add' if v > 1 else 'xor'} var {x} {e}")
        return "\n".join(out) + "\n"

    def text(self):
        w = lambda name, l: f"{name} {len(l)} {' '.join(map(str, l))}\n"
        return (w("vars", self.vars) + w("tmps", [t[0] for t in self.tmps]) + w("mems", self.mems) + f"gives {self.gives}\nfirst {self.first}\nbody\n{self.body}"
                + "".join(f"block {k}\n{b}" if b else f"own {k}\n" for k, b in self.parts) + ("early\n" if self.early else "end\n"))

    def state(self):
        r = self.r
        lo, n = r.choice((0, 0, 1, 3)), r.choice((0, 1, 2, 7, 15, 16, 17, 31, 33, r.randrange(48)))
        enough = lo + n + 18
        mem = [[self.edge(w) if r.random() < .3 else r.choice((0, 1, 34, 7)) for _ in range(enough if r.random() < .8 else r.randrange(enough))] for w in self.mems]
        return lo, n, [self.edge(w) for w in self.vars], mem


def calls(m, name, states):
    """C that runs this loop from each state and prints what is there then, as `blocks run` does."""
    c = lambda w: "bool" if w == 1 else f"u{next(b for b in (8, 16, 32, 64, 128) if b >= w)}"
    out = []
    for lo, n, var, mem in states:
        put = [f"{c(w)} v{x} = {v}ull;" for x, (w, v) in enumerate(zip(m.vars, var))]
        put += [f"u{w} m{p}[{max(1, len(a))}] = {{{', '.join(f'{v}ull' for v in a)}}};" for p, (w, a) in enumerate(zip(m.mems, mem))]
        args = [str(lo), str(n)] + [f"&v{x}" for x in range(len(var))] + [x for p, a in enumerate(mem) for x in (f"m{p}", str(len(a)))] + ["&ret"]
        put.append(f"{c(m.gives)} ret = 0; u32 r = {name}({', '.join(args)}); if (r == 1) printf(\"1 %llu\", (u64)ret); else printf(\"%u\", r);")
        put += [f"if (r != 1) printf(\" %llu\", (u64)v{x});" for x in range(len(var))]
        put += [f"printf(\" |\"); for (u32 j = 0; j < {len(a)}; j++) printf(\" %llu\", (u64)m{p}[j]);" for p, a in enumerate(mem)]
        out.append("{ " + " ".join(put) + " puts(\"\"); }")
    return f"static __attribute__((noinline)) void do_{name}(void) {{\n" + "\n".join(out) + "\n}\n"


# What the C says, and what it should not say. That at most `k` turns are left at an early start is always so, and can't be planted.
PLANTED = {
    "one more element than there is": (r"\+ (\d+) > len", lambda m: f"+ {int(m[1]) - 1} > len"),
    "one element too few": (r"\+ (\d+) > len", lambda m: f"+ {int(m[1]) + 1} > len"),
    "after a give-up it goes on behind the block": (r"\{ i = lo_; goto up(\d+); \}", lambda m: f"{{ i = lo_; goto level{int(m[1]) + 1}; }}"),
    "the early start begins before the loop": (r" && end\d+ - lo >= \d+", ""),
    "a failed early start leaves the turn where it is": (r"\{ i = lo_; goto plain; \}", "goto plain;"),
    "in the compiler's own block only the last turn may fail": (r"bad(\d+) \|=", r"bad\1 ="),
    "the same, with 32 bits": (r"if \(bad8 \| bad16 \| bad32 \| bad64\)", "if (bad8 | bad16 | bad64)"),
    "it writes back one place further": (r"memcpy\((m\d+) \+ i \+ (\d+)", lambda m: f"memcpy({m[1]} + i + {int(m[2]) + 1}"),
    "it writes back a variable before it is sure": (r"w(\d+) = (.*);\n", lambda m: f"v{m[1]} = w{m[1]} = {m[2]};\n"),
    "a mask widens with zeros": (r"\(S(\d+_\d+)\)", r"(L\1)"),
    "odd widths keep what is above them": (r" & (16777215|7|1099511627775)ull\)", ")"),
    "a vector with a 0 has nothing in it": (r"__builtin_reduce_max", "__builtin_reduce_min"),
    "the first lane is one further": (r"= \(u(\d+)\)\(first(\d+_\d+)\(", r"= (u\1)(1 + first\2("),
    "a sum of bytes wraps at 256": (r"(reduce_add\((?:ASKED_\()?__builtin_convertvector\(.*, L\d+)_16", r"\1_8"),
    "less than, or the same": (r"(?m)^(const L.*) < ", r"\1 <= "),
    "words are multiplied with a sign": (r"\(u32\)(\w+) \* \(u32\)", r"(i32)\1 * (i32)"),
    "the first turns are left out": (r"n < (\d) \? i \+ n : i \+ \d; goto plain", r"n < \1 ? i + n : i + \1; i = end0 < i + \1 ? end0 : i + \1; goto plain"),
    "a stop forgets the variables": (r"goto done;", "return at_;"),
    "the last turn is left out": (r"plain: for \(; i < (end\d+);", r"plain: for (; i + 1 < \1 || (i = \1, 0);"),
}


def batch(seed, loops, at, wrong=None, make=Make):
    """How many states were the same, and what wasn't."""
    r, all_, text = random.Random(seed), [], HEAD
    none = {}
    for k in range(loops):
        m = make(r)
        states = [m.state() for _ in range(STATES)]
        (at / f"{k}").write_text(m.text())
        (at / f"{k}.s").write_text("\n".join(" ".join(map(str, [lo, n, *var, *(x for a in mem for x in (len(a), *a))])) for lo, n, var, mem in states))
        got = sp.run([TOOL, "print", at / f"{k}", f"f{k}"], capture_output=True, text=True)
        if got.returncode:
            why = (got.stdout or got.stderr).strip()
            none[why] = none.get(why, 0) + 1
            continue
        want = sp.run([TOOL, "run", at / f"{k}", at / f"{k}.s"], capture_output=True, text=True).stdout
        c = re.sub(*wrong, got.stdout) if wrong else got.stdout
        if wrong and c == got.stdout:
            continue
        text += c + calls(m, f"f{k}", states)
        all_.append((k, [" ".join(x.split()) for x in want.strip().splitlines()]))
    text += "int main(void) {\n" + "".join(f'puts("#"); do_f{k}();\n' for k, _ in all_) + "return 0; }\n"
    (at / "all.c").write_text(text)
    bad, same, ends = [], 0, {}
    for how in (["-O1", "-fsanitize=undefined", "-fno-sanitize-recover=all"], ["-O3"])[:1 if wrong else 2]:
        made = sp.run(["clang", "-w", "-I", HERE, *NO_SLP, *how, at / "all.c", "-o", at / "all"], capture_output=True, text=True)
        if made.returncode:
            return 0, [f"seed {seed}: Clang says {made.stderr[:1500]}"], none, ends
        try:
            ran = sp.run([at / "all"], capture_output=True, text=True, timeout=20)
        except sp.TimeoutExpired:
            return same, [*bad, f"seed {seed}: the core comes to an end, and the C doesn't"], none, ends
        if ran.returncode:
            bad.append(f"seed {seed} {how[0]}: {ran.returncode} {ran.stderr[:1000]}")
        got = [[" ".join(x.split()) for x in part.strip().splitlines()] for part in ran.stdout.split("#\n")[1:]]
        for (k, want), have in zip(all_, got):
            for n, (a, b) in enumerate(zip(want, have)):
                ends[a.split()[0] if a[0] in "01" else "stop"] = ends.get(a.split()[0] if a[0] in "01" else "stop", 0) + 1
                same += a == b
                if a != b and len(bad) < 4:
                    bad.append(f"seed {seed} {how[0]}, loop {k}, state {n}\n  core {a[:300]}\n  C    {b[:300]}")
            if len(want) != STATES or len(have) != STATES:
                bad.append(f"seed {seed}, loop {k}: {len(want)} and {len(have)} states")
    return same, bad, none, ends


if __name__ == "__main__":
    if sys.argv[1:2] == ["--plant"]:
        names = [n for n in PLANTED if not sys.argv[2:] or any(w in n for w in sys.argv[2:])]
        def look(k, name):                                  # until it finds something
            for tries in range(6):
                with tempfile.TemporaryDirectory() as d:
                    if any("core" in b or "seed" in b for b in batch(70000 + 100 * k + tries, 25, Path(d), PLANTED[name])[1]):
                        return tries + 1
        with ThreadPoolExecutor(6) as pool:
            got = list(pool.map(look, range(len(names)), names))
        for n, tries in zip(names, got):
            print(f"{'NOT FOUND' if tries is None else f'found in {25 * tries} loops'}: {n}")
        sys.exit(None in got)
    seed, loops = (int(x) for x in (sys.argv[1:] + ["1", "400"][len(sys.argv) - 1:])[:2])
    size = 25
    with ThreadPoolExecutor(6) as pool, tempfile.TemporaryDirectory() as d:
        def go(k):
            at = Path(d, str(k))
            at.mkdir()
            return batch(seed * 1000 + k, size, at)
        got = list(pool.map(go, range(loops // size)))
    bad = [b for g in got for b in g[1]]
    print("\n".join(bad[:8]))
    none, ends = {}, {}
    for g in got:
        for part, to in ((g[2], none), (g[3], ends)):
            for k, v in part.items():
                to[k] = to.get(k, 0) + v
    print(f"{sum(g[0] for g in got)} runs the same, {len(bad)} complaints. Ends: {ends}. No C for {sum(none.values())} of {loops}: {none}")
    sys.exit(bool(bad))
