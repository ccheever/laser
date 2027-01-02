"""Can what an operation on vectors really gives come in a proof as well? lanes_proved.py [SEED [MANY [PROCESSES]]] [--plant]

lanes.py compares the form that ships with the loop that the prover sees, and clang compiles both. But the prover reads that loop by itself, and not always as clang does: a cast between vectors of floats and words
keeps the bits in C, and CBMC 6.11 takes it for one of numbers. So `stops` showed of `pick` what no run gives.
Here each operation runs on random numbers. Then a function claims that exactly this doesn't come, and the prover has to find that it does. `--plant` changes one bit of each result, and then it must not."""
import ctypes
import importlib.util
import os
import random
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path[:0] = [str(HERE.parent), str(HERE)]
os.environ.setdefault("LASER_CACHE", tempfile.mkdtemp())
import laser  # noqa: E402
import stops  # noqa: E402
from laws import library  # noqa: E402
from program import REALS, Program  # noqa: E402
from question import question  # noqa: E402

spec = importlib.util.spec_from_file_location("lane_tests", HERE / "lanes.py")      # the compiler has a file of this name as well
tests = importlib.util.module_from_spec(spec)
spec.loader.exec_module(tests)
SIZE = tests.SIZE
bits_of = lambda w: 8 if w == "bool" else SIZE[w]


def ran(rows, seed):
    """Each operation with random numbers, as it ships: what went in and what came, as words."""
    r = random.Random(seed)
    with tempfile.TemporaryDirectory() as d:
        at = Path(d, "ops.lsr")
        at.write_text(tests.text(rows))
        g = Program(at)
        c = library(g)
        if g.errors:
            raise SystemExit("\n".join(f"{at.name}:{e.at & 65535}: {e.what}" for e in g.errors[:20]))
        lib = tests.built(d, "ops", c)
        for i, (e, given, (w, n)) in enumerate(rows):
            went = [r.randint(0, n) if g == "k" else [tests.number(r, g[0]) for _ in range(g[1])] for g in given]
            ins = [ctypes.c_uint32(xs) if g == "k" else (ctypes.c_uint8 * (g[1] * SIZE[g[0]] // 8 + 64))(*b"".join(x.to_bytes(SIZE[g[0]] // 8, "little") for x in xs)) for g, xs in zip(given, went)]
            size = bits_of(w) // 8
            out = (ctypes.c_uint8 * (size * max(n, 1) + 64))()
            f = getattr(lib, f"op{i}")
            f.restype = None
            f(*ins, out)
            yield i, e, given, (w, n), went, [int.from_bytes(bytes(out[k * size:k * size + size]), "little") for k in range(max(n, 1))]


def is_nan(x, w):
    return w in REALS and x << 1 & (1 << SIZE[w]) - 1 > (0xFF << 24 if SIZE[w] == 32 else 0x7FF << 53)


def claims(case):
    """A function that says: this doesn't come."""
    i, e, given, (w, n), went, came = case
    many = lambda w, n, xs: f"u{SIZE[w]}x{n}([{', '.join(map(str, xs))}])"
    signed = lambda x, w: x - (1 << SIZE[w]) * (w[0] == "i" and x >> SIZE[w] - 1)
    one = lambda a, x, w: f"{a} != {a}" if is_nan(x, w) else f"bits({a}) == {x}" if w in REALS else f"{a} == {signed(x, w)}"
    if "k" in given:                                        # the first elements of an array, and zeros behind them
        (gw, gn), xs = given[0], went[0]
        lines = [f"fn q{i}(x: {gw}[{gn}], k: u32):", f"\tneeds k == {went[1]}", *(f"\tneeds {one(f'x[{j}]', x, gw)}" for j, x in enumerate(xs))]
    else:
        lines = [f"fn q{i}({', '.join(f'{a}_: u{SIZE[gw]}x{gn}' for a, (gw, gn) in zip('xyz', given))}):"]
        lines += [f"\tneeds {a}_.eq({many(gw, gn, xs)}).all()" for a, (gw, gn), xs in zip("xyz", given, went)]
        lines += [f"\tlet {a} = {a}_{'' if gw[0] == 'u' else f' as {gw}x{gn}'}" for a, (gw, gn) in zip("xyz", given)]
    lines.append(f"\tlet o = {e}")
    if n and w not in REALS:
        same = f"(o as u{SIZE[w]}x{n}).eq({many(w, n, came)}).all()" if w[0] != "u" else f"o.eq({many(w, n, came)}).all()"
    elif n:
        same = " and ".join(one(f"o[{j}]", x, w) for j, x in enumerate(came))
    else:
        same = ("o" if came[0] else "not o") if w == "bool" else one("o", came[0], w)
    return "\n".join([*lines, f"\tassert not ({same})"]) + "\n"


def ask(cases):
    """Of which of these does the prover say that it can't come?"""
    out = []
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "claims.lsr")
        path.write_text("".join(map(claims, cases)))
        last, at = {}, 0                                    # where the claim of each one stands
        for c in cases:
            at += claims(c).count("\n")
            last[f"q{c[0]}"] = at
        try:
            g = stops.Model(path)
        except Exception as e:
            return [(c, f"refused: {getattr(e, 'what', e)}") for c in cases] if len(cases) == 1 else [x for c in cases for x in ask([c])]
        for c in cases:
            d = g.decls[f"q{c[0]}"]
            g.function(d)
            if why := g.made[g.cname(d)].get("why"):
                out.append((c, f"refused: {why}"))
                continue
            got = stops.answer(laser.CBMC, question(g, d), 40.0)
            if not isinstance(got, dict) or got.get("late"):
                out.append((c, "no answer: " + ("late" if isinstance(got, dict) else str(got))))
                continue
            lines = {int(g.where(int(code) & 0xFFFFFF).rsplit(":", 1)[1]) for codes in got["open"] for code in codes}
            out.append((c, "can come" if last[f"q{c[0]}"] in lines else "RULED OUT"))
    return out


def main():
    words = [x for x in sys.argv[1:] if not x.startswith("--")]
    plant = "--plant" in sys.argv
    seed, many, processes = (int(x) for x in [*words, *("1", "300", str(min(8, os.cpu_count() or 4)))[len(words):]])
    rows = [*tests.programs(), *tests.special()]
    rows = random.Random(seed).sample(rows, min(many, len(rows)))
    cases = list(ran(rows, seed))
    if plant:
        cases = [c for c in cases if not any(is_nan(x, c[3][0]) for x in c[5])]
        for c in cases:
            c[5][0] ^= 1
    with ProcessPoolExecutor(processes) as pool:
        got = [x for xs in pool.map(ask, [cases[k:k + 12] for k in range(0, len(cases), 12)]) for x in xs]
    count = {how: sum(h.startswith(how) for _, h in got) for how in ("can come", "RULED OUT", "no answer", "refused")}
    print(f"lanes_proved: {len(got)} operations, " + ", ".join(f"{k} {how}" for how, k in count.items() if k))
    if plant:
        print("\n".join(f"{c[1]} on {c[2]}: {how}" for c, how in got if how != "RULED OUT")[:3000])
        return count["RULED OUT"] < 0.95 * len(got)         # a few ask for bits that nobody knows, such as those of a NaN that `pick` mixes with others
    print("".join(f"no answer in time: {c[1]} on {c[2]}\n" for c, how in got if how == "no answer: late"), end="")
    bad = [f"{how}: {c[1]} on {c[2]} with {c[4]} gives {c[5]}" for c, how in got if how not in ("can come", "no answer: late")]
    print("\n".join(x[:400] for x in bad[:12]) or "as it should be")
    return bool(bad) or count["no answer"] > 0.05 * len(got)


if __name__ == "__main__":
    sys.exit(main())
