"""Two pieces of one array, handed to one function: `stops` has to list every pair that may meet, and none of which the cuts show that it doesn't. First those of `meets.lsrr`.

    python3 meets.py [SEED] [HOW MANY]

Each function here cuts pieces from pieces, gives some of them names, and sees some as something else. Which bytes they are is known here, so the answer is as well.
Behind each pair stands `1 / at`, which can fail. If `stops` doesn't list it, it takes the pair for one that always meets, and looks at nothing after it."""
import random, re, subprocess, sys, tempfile
from pathlib import Path

HERE = Path(__file__).parent
HEAD = """record Pair: a, b: u32
record Row: k: u32, xs: u32[64]
record Bag: l: u32[+], rows: Row[+], b: Row, four: Row[4]
fn u_u(a: u32[], edit b: u32[]) -> bool: return a.len < b.len
fn u_p(a: u32[], edit b: Pair[]) -> bool: return a.len < b.len
fn p_u(a: Pair[], edit b: u32[]) -> bool: return a.len < b.len
fn p_p(a: Pair[], edit b: Pair[]) -> bool: return a.len < b.len
"""
ROOTS = [("m", "m"), ("t.l", "l"), ("t.b.xs", "b"), ("r.xs", "r"), ("t.rows[i].xs", "i"), ("t.rows[j].xs", "j"), ("t.four[2].xs", "f"), ("t.four[i].xs", "4i"), ("t.four[j].xs", "4j")]


class One:
    """The body of a function, and what each piece in it is: its text, the array that it is cut from, the first byte, how many, `u` or `p`, and whether a view is on the way."""

    def __init__(self, rng):
        self.rng, self.lines, self.pieces = rng, [], [(text, base, 0, 256, "u", False) for text, base in rng.sample(ROOTS, 2)]
        self.vars = {}

    def number(self, n):
        """The same number as itself, as a variable that nobody knows more of, or as a sum."""
        how = self.rng.randrange(4)
        if how == 0 and n < 60:
            v = self.vars.setdefault(n, "abcdefgh"[len(self.vars)]) if len(self.vars) < 8 or n in self.vars else str(n)
            return v
        return f"{self.vars[n]}" if how == 1 and n in self.vars else str(n)

    def cut(self, p):
        text, base, at, size, t, view = p
        w = 4 if t == "u" else 8
        n = size // w
        lo = min(self.rng.randint(0, n), self.rng.randint(0, n))
        hi = max(self.rng.randint(lo, n), self.rng.randint(lo, n)) if self.rng.random() < .9 else lo
        a, b = self.number(lo), self.number(hi if (way := self.rng.random() < .6) else hi - lo)
        return f"{text}[{a}{'..<' if way else '..+'}{b}]", base, at + lo * w, (hi - lo) * w, t, view

    def seen(self, p):
        text, base, at, size, t, view = p
        if text.endswith("]") is False and " " in text or size % 8 or not size:
            return p
        return f"({text} as {'Pair' if t == 'u' else 'u32'}[])", base, at, size, "p" if t == "u" else "u", True

    def named(self, p):
        n = f"x{len(self.lines)}"
        text = p[0][1:-1] if p[0].startswith("(") else p[0]
        self.lines.append(f"edit {n} = {text}")
        return (n, *p[1:])

    def whole(self):
        p = [self.pieces[0], self.rng.choice(self.pieces[:1] * 3 + self.pieces)]
        for k in 0, 1:
            for _ in range(self.rng.choice((1, 1, 2, 3))):
                p[k] = self.cut(p[k])
                if self.rng.random() < .25:
                    p[k] = self.named(self.seen(p[k]))
                elif self.rng.random() < .3:
                    p[k] = self.named(p[k])
                    self.pieces.append(p[k])
        x, y = p
        both = {x[1], y[1]}
        same = x[1] == y[1] or both in ({"i", "j"}, {"4i", "4j"}, {"f", "4i"}, {"f", "4j"})
        meet = same and x[3] and y[3] and x[2] < y[2] + y[3] and y[2] < x[2] + x[3]
        return f"{x[4]}_{y[4]}({x[0]}, edit {y[0]})", bool(meet), not (x[5] or y[5])


FIELDS = """record Pair: a, b: u32
record Row: k: u32, xs: u32[8], ps: Pair[4]
fn puts(edit x, edit y: u32, z: u32): x = z
fn both(edit x: u32[], edit y: u32) -> bool: return x.len > y
fn of_one(edit ps: Pair[], at, i: u32):
	if i >= ps.len: return
	puts(edit ps[i].a, edit ps[i].b, 1)
	let _ = 1 / at
fn of_a_piece(edit ps: Pair[], at, i: u32):
	if i > 1 or ps.len < 2: return
	puts(edit ps[0..<2][i].b, edit ps[0..<2][i].a, 1)
	let _ = 1 / at
fn beside(edit rs: Row[], at, i: u32):
	if i >= rs.len: return
	let _ = both(edit rs[i].xs[0..<4], edit rs[i].k)
	puts(edit rs[i].xs[1], edit rs[i].ps[1].a, 1)
	puts(edit rs[i].ps[1].a, edit rs[i].ps[1].b, 1)
	let _ = 1 / at
"""


def listed(p):
    """Which functions of this file `stops` lists because of two names for one place, and which because of the last line."""
    r = subprocess.run([sys.executable, "-B", str(HERE.parent / "laser.py"), "stops", str(p)], capture_output=True, text=True)
    said = dict(re.findall(rf"^{p.name}:\d+ (\w+): \d+ of \d+ checks may fail\n((?:    .*\n)*)", r.stdout, re.M))
    if not re.search(rf"^\d+ of \d+ functions fail no check", r.stdout, re.M):
        sys.exit(r.stdout + r.stderr)
    return [{n for n, x in said.items() if y in x} for y in ("two names for one place", "the result does not fit")]


def main(seed=1, many=150):
    fixed = HERE / "meets.lsrr"
    want, got = set(re.findall(r"^fn (\w+_(?:bad|open))\(", fixed.read_text(), re.M)), listed(fixed)[0]
    if want != got:
        print("meets.lsrr: not listed:", *sorted(want - got), "and listed though they are fine:", *sorted(got - want))
        return 1
    rng, text, want = random.Random(seed), HEAD, {}
    for k in range(many):
        one = One(rng)
        call, meet, clear = one.whole()
        need = "".join(f"\tif {v} != {n}: return\n" for n, v in one.vars.items())
        args = "".join(f", {v}" for v in one.vars.values())
        text += (f"fn f{k}(edit m: u32[], edit t: Bag, edit r: Row, at, i, j{args}: u32):\n\tif m.len < 64 or t.l.len < 64 or i >= t.rows.len or j >= t.rows.len or i > 3 or j > 3: return\n{need}"
                 + "".join(f"\t{x}\n" for x in one.lines) + f"\tlet _ = {call}\n\tlet _ = 1 / at\n")
        want[k] = meet, clear, call
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "meets.lsrr")
        p.write_text(FIELDS)
        blind = {"of_one", "of_a_piece", "beside"} - listed(p)[1]
        p.write_text(text)
        got, seen = listed(p)
        blind |= {f"f{k}" for k in want} - seen
    silent = [k for k, (meet, _, _) in want.items() if meet and f"f{k}" not in got]
    false = [k for k, (meet, clear, _) in want.items() if not meet and clear and f"f{k}" in got]
    for what, ks in ("MEET, AND NOBODY SAYS SO", silent), ("apart, and it isn't seen", false):
        for k in ks[:5]:
            print(what, re.search(rf"^fn f{k}\(.*?(?=^fn |\Z)", text, re.M | re.S)[0], sep="\n")
    if blind:
        print("nobody looks at what comes after the two pieces in", *sorted(blind))
    n = sum(m for m, _, _ in want.values())
    print(f"{n} of {many} pairs of pieces meet, and `stops` lists {'all' if not silent else n - len(silent)} of them; {len(false)} of the others that it should see aren't seen")
    return bool(silent or false or blind)


if __name__ == "__main__":
    sys.exit(main(*map(int, sys.argv[1:])))
