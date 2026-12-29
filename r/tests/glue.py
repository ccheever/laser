"""Does the C around machine code do what `Full.run` in `blocks/Blocks/Machine.lean` says? Random loops with random instructions, right or wrong, from states with edge values: LLP 0068.010.

python3 -B tests/glue.py [SEED] [LOOPS], or `--plant` to see that it finds mistakes in the C. What is rare in programs happens here all the time: a block gives up after others have run, a piece
ends before the others do, only two blocks may follow each other, a block looks further than its own turns, and a loop starts somewhere in the middle."""
import random
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path[:0] = [str(Path(__file__).resolve().parent.parent), str(Path(__file__).resolve().parent)]
import asm  # noqa: E402
from print import WORDS, Make, batch  # noqa: E402

LOAD = {8: ("ldrb", "w"), 16: ("ldrh", "w"), 32: ("ldr", "w"), 64: ("ldr", "x")}


class Core:
    """As much of `lower.Program` as `asm.py` looks at."""

    def __init__(self, m):
        self.outer = {f"a{x}": (x, f"u{w}") for x, w in enumerate(m.vars)}
        self.pieces = {f"p{x}": (x, f"u{w}") for x, w in enumerate(m.mems)}
        self.loop, self.body = (0, 0, "i"), [s.split() for s in m.body.split("\n") if s]

    def bits(self, t):
        return int(t[1:])


class Machine(Make):
    def __init__(self, r):
        self.r = r
        self.vars, self.mems = [r.choice(WORDS) for _ in range(r.randrange(1, 4))], [r.choice(WORDS) for _ in range(r.randrange(1, 4))]
        self.gives, self.tmps, self.first, self.single = r.choice(WORDS), [], 0, {}
        self.body, self.parts = self.steps(False), []
        if r.random() < .4:                                 # only a loop that changes nothing may start its last block early
            self.body = "".join(f"{s}\n" for s in self.body.split("\n") if s and s.split()[0] not in ("set", "store"))
        for k in sorted(r.sample((1, 2, 4, 8), r.randrange(3)), reverse=True):
            self.parts.append((k, self.steps(True) if r.random() < .6 else None))
        self.early = r.random() < .5
        core = Core(self)
        self.arms = [asm.Block(("asm", 0, "f", k, r.choice((0, 0, 1, 2, 3)), self.raw(k), 1), core, lambda n: None, {}).text() for k in sorted(r.sample((1, 2, 3, 4, 8), r.choice((1, 1, 2, 3))), reverse=True)]

    def raw(self, k):
        r = self.r
        enter, block, leave, ways = ["mov c.x, #0", f"mov e.x, #{r.randrange(5)}"], [], [], {}
        # A variable is as wide as it is: what is above has to be cut before it is looked at.
        look = lambda x: [f"mov s.x, a{x}.x"] if self.vars[x] == 64 else [f"uxt{'bhw'[(8, 16, 32).index(self.vars[x])]} s.x, a{x}.w" if self.vars[x] < 32 else f"mov s.w, a{x}.w"]
        if r.random() < .4:
            enter += [*look(r.randrange(len(self.vars))), f"cmp s.x, #{r.choice((0, 1, 7, 34))}", f"b.{r.choice(('eq', 'hi', 'ne', 'ls'))} out"]
        loaded = []
        for t in range(r.randrange(1, 4)):                  # look at something first, for only then a block may give up
            p = r.randrange(len(self.mems))
            w, off = self.mems[p], r.choice((0, 0, k - 1, k - 1, k, k + 2, r.randrange(k + 1)))
            op, reg = LOAD[w]
            block.append(f"{op} t{t}.{reg}, [p{p}, " + ("i]" if r.random() < .3 else f"#{off * w // 8}]"))
            loaded.append(t)
            if r.random() < .5:
                block += [f"cmp t{t}.x, #{r.choice((0, 1, 7, 34))}", f"b.{r.choice(('eq', 'eq', 'eq', 'hi'))} {r.choice(('out', 'out', 'found'))}"]
        if any("found" in x for x in block):
            ways["found"] = r.choice((["return e.x"], [f"return t{loaded[0]}.x"], [f"add t9.x, t{loaded[0]}.x, #{r.randrange(9)}", "return t9.x"], ["return i.x"]))
        block += [f"add c.x, c.x, t{t}.x" for t in loaded] + ["add e.x, e.x, #1"]
        for _ in range(r.randrange(3)):
            x = r.randrange(len(self.vars))
            block.append(f"{r.choice(('add', 'eor'))} a{x}.x, a{x}.x, {r.choice(('c.x', 'e.x'))}")
        for p in r.sample(range(len(self.mems)), r.randrange(len(self.mems) + 1)):
            op, reg = LOAD[self.mems[p]]
            block.append(f"{op.replace('ld', 'st')} {r.choice(('c', 'e'))}.{reg}, [p{p}, #{r.randrange(k) * self.mems[p] // 8}]")
        if r.random() < .3 and "found" not in ways:         # a way out after all that has changed
            block += [f"cmp c.w, #{r.randrange(400)}", "b.eq late"]
            ways["late"] = ["return c.x"]
        for x in range(len(self.vars)):
            if r.random() < .4:
                leave.append(f"add a{x}.x, a{x}.x, {r.choice(('c.x', 'e.x'))}")
        text = ["\tenter:", *(f"\t\t{x}" for x in enter), *(f"\t{x}" for x in block), "\tleave:", *(f"\t\t{x}" for x in leave)]
        return "\n".join(text + [y for n, l in ways.items() for y in (f"\t{n}:", *(f"\t\t{x}" for x in l))])

    def text(self):
        return super().text() + "".join(self.arms)


# Mistakes in the C, that each have to be found.
PLANTED = {
    "one more element than there is": (r"\((\d+) > (len\d+) \|\| at > len\d+ - \d+\) m = 0; else if \(\(len\d+ - \d+ - at\)", lambda m: f"({int(m[1]) - 1} > {m[2]} || at > {m[2]} - {int(m[1]) - 1}) m = 0; else if (({m[2]} - {int(m[1]) - 1} - at)"),
    "one block too many": (r"/ (\d+) \+ 1 < m\) m = (.*?) \+ 1;", r"/ \1 + 2 < m) m = \2 + 2;"),
    "all turns find their elements, so no block looks too far": (r"(?m)^if \((\d+ > len)", r"if (all) ; else if (\1"),
    "nobody asks if all turns find their elements": (r"const int all = 1.*;", "const int all = 1;"),
    "the most blocks are forgotten": (r"if \(m > \d+\) m = \d+;", ""),
    "after a give-up it says that all blocks ran": (r"\*left = x\d+_;", "*left = 0;"),
    "the turns of a block that gave up are done twice": (r"if \(r\) return r; i \+= \d+; n -= \d+;", "if (r) return r;"),
    "the turns of a block that gave up are left out": (r"if \(RARE\(left\)\) \{ const u32 r = \w+\(.*?\);", "if (RARE(left)) { const u32 r = 0;"),
    "the early start begins before the loop": (r"n == 0 \|\| i \+ n - lo < \d+", "n == 0 || i + n < 1"),
    "after an early start the rest runs again": (r"if \(at != i\) \{ if \(left\) break; return 0; \}", "if (at != i) break;"),
    "an early start that gave up is taken for a good one": (r"if \(at != i\) \{ if \(left\) break; return 0; \}", "if (at != i) return 0;"),
    "nobody hears that `enter` refused": (r"if \(RARE\(x\d+_ == 2\)\) return 2;", ""),
}


if __name__ == "__main__":
    if sys.argv[1:2] == ["--plant"]:
        def look(k, name):
            for tries in range(8):
                with tempfile.TemporaryDirectory() as d:
                    if any("core" in b or "seed" in b for b in batch(90000 + 100 * k + tries, 25, Path(d), PLANTED[name], Machine)[1]):
                        return tries + 1
        with ThreadPoolExecutor(6) as pool:
            got = list(pool.map(look, range(len(PLANTED)), PLANTED))
        for n, tries in zip(PLANTED, got):
            print(f"{'NOT FOUND' if tries is None else f'found in {25 * tries} loops'}: {n}")
        sys.exit(None in got)
    seed, loops = (int(x) for x in (sys.argv[1:] + ["1", "200"][len(sys.argv) - 1:])[:2])
    with ThreadPoolExecutor(6) as pool, tempfile.TemporaryDirectory() as d:
        def go(k):
            at = Path(d, str(k))
            at.mkdir()
            return batch(seed * 1000 + k, 25, at, None, Machine)
        got = list(pool.map(go, range(loops // 25)))
    bad = [b for g in got for b in g[1]]
    print("\n".join(bad[:8]))
    none, ends = {}, {}
    for g in got:
        for part, to in ((g[2], none), (g[3], ends)):
            for k, v in part.items():
                to[k] = to.get(k, 0) + v
    print(f"{sum(g[0] for g in got)} runs the same, {len(bad)} complaints. Ends: {ends}. No C for {sum(none.values())} of {loops}: {none}")
    sys.exit(bool(bad))
