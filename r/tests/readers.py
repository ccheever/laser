"""Do both readers of a loop give each expression the same type? python3 -B tests/readers.py

body.py writes the loop as it stands, and own.py works out what its turns do, many at a time. A number that stands alone takes the type that is wanted where it stands. If the two want different ones there,
`1 << k` has 32 bits in the one and 64 in the other. That was so for the index of an array of 8 GB. So this writes a loop for each place where such a number can stand, and asks both."""
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent.parent))      # before tests/, which has a names.py as well
import body  # noqa: E402
import own  # noqa: E402
from laws import library  # noqa: E402
from program import Program  # noqa: E402

LOOSE = ("1 << k", "1 <<% k", "(1 if c else 2)", "(0 if c else 1) + 1", "(3 if c else 4) *% 2", "1 + 2", "~(1 if c else 0)", "-(1 if c else 2)", "min(1, 2 if c else 3)", "(1 << k) + 1", "max(1 << k, 3)", "(1 << k) >> 1",
         "(200 if c else 100) + 100", "(5 if c else 6) - 5", "((1 if c else 2) if c else 3)", "1 << (k & 3)", "(1 if c else 2) << k", "3 if k > 1 << 2 else 1 << k", "(1 << k) & 7", "1 << k | 1", "(7 if c else 9) % 5", "(7 if c else 9) / 2")
WORDS = ("u8", "u16", "u32", "u64", "i8", "i16", "i32", "i64")
# What a turn does with such a number, E, and a list of words, T.
FOR_WORDS = ("to[i] = E", "to[i] +%= E", "to[i] = (E) +% to[i]", "to[i] = to[i] +% (E)", "if to[i] > E: to[i] = 1", "if E == to[i]: to[i] = 1", "to[i] = to[i] >> ((E) & 3)", "let z = E; to[i] = T(z & 1)", "let z: T = E; to[i] = z",
             "var z: T = E; z +%= 1; to[i] = z", "to[i] = T(E)", "to[i] = E if c else to[i]", "to[i] = min(to[i], E)", "let z: T = E else: 1; to[i] = z", "to[i] = same_T(E)", "to[i] = same_T(x: E)", "let q = R_T(a: E, b: 1); to[i] = q.a")
FOR_BYTES = ("to[i] = h.b[E]", "to[i] = h.few[E]", "to[i] = h.l[E]", "to[i] = xs[E]", "to[i] = h.b[u64(i) + (E)]", "to[i] = xs[i + (E)]", "let p = xs[E..+4] as u32; to[i] = u8(p & 255)", "let p = h.b[E..+4] as u32; to[i] = u8(p & 255)",
             "let p = xs[E] else: 3; to[i] = p", "to[i] = h.rows[E].x[i % 4]", "if u64(to[i]) == E: to[i] = 0", "assert E < 1000000; to[i] = 1", "if to[i] == 77: return E", "s = s +% u64(E)")
HEAD = "record Row: x: u8[4]\nrecord Heap: b: u8[0x200000000], few: u8[256], l: u8[+], rows: Row[64]\n" + "".join(f"fn same_{t}(x: {t}) -> {t}: return x\nrecord R_{t}: a, b: {t}\n" for t in WORDS)


def asked(job):
    """How many expressions both have read, and those for which they don't agree."""
    t, turn, seen = *job, ({}, {})

    def noting(cls, k):
        was = cls.expr

        def expr(self, e, want=None):
            got = was(self, e, want)
            seen[k].setdefault(id(e), (e, set()))[1].add(got[0])
            return got
        cls.expr = expr
        return was
    was, taken = (noting(body.Body, 0), noting(own.Turn, 1)), own.called
    done = []
    own.called = lambda turn, *a: done.append(turn) or taken(turn, *a)
    try:
        with tempfile.TemporaryDirectory(prefix="laser-") as d:
            f = Path(d, "p.lsr")
            f.write_text(HEAD + "".join(f"pub fn f{n}(h: Heap, xs: u8[], edit to: {t}[], k: u32, c: bool) -> u64:\n\tvar s: u64 = 0\n\tfor i in 0..<to.len:\n"
                                        + "".join(f"\t\t{x}\n" for x in turn.replace("T", t).replace("E", e).split("; ")) + "\treturn s\n" for n, e in enumerate(LOOSE)))
            g = Program(f)
            library(g, quick=True)
    finally:
        body.Body.expr, own.Turn.expr, own.called = *was, taken
    both = [(e, seen[0][i][1], ts) for i, (e, ts) in seen[1].items() if i in seen[0]]
    wrong = [f"{t}, `{turn}`: {e[0]} {e[2]} is {min(b - a, key=str)} where many turns are done at once, and {min(a, key=str)} in the loop" for e, a, b in both if b - a and len(e) > 2]
    return len(both), len(done), wrong


def main():
    jobs = [(t, turn) for t in WORDS for turn in FOR_WORDS] + [("u8", turn) for turn in FOR_BYTES]
    with ProcessPoolExecutor(6) as pool:
        got = list(pool.map(asked, jobs))
    wrong = [x for *_, w in got for x in w]
    print(*wrong[:12], sep="\n", end="\n" * bool(wrong))
    print(f"{len(jobs) * len(LOOSE):,} loops, some of them wrong, {sum(n for _, n, _ in got):,} many turns at a time, {sum(n for n, *_ in got):,} expressions that both have read, and {len(wrong)} have two types")
    return not wrong and sum(n for _, n, _ in got) > len(jobs) * len(LOOSE) // 2


if __name__ == "__main__":
    sys.exit(not main())
