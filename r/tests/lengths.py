"""Is a list really as long as `stops` says after a call? python3 -B tests/lengths.py [SEED] [--all] [--plant] [--open]. LLP 0068.038.000.

All small programs: each way to change a list or what is in it, called in each way, up to three calls deep. Afterwards the place that was there before is asked for. A run with small
lists tells whether it can be gone, and `stops` may not call that shown. It also has to show most of those that never go. Three calls deep there are many, so only some of them are asked
about, others for each seed, or `--all`. With `--plant` a wrong prover, which thinks that no call makes a list shorter, has to be found, and `--open` tells what could be shown and isn't."""
import ctypes
import itertools
import random
import re
import subprocess as sp
import sys
import tempfile
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE.parent))
import stops
from laser import CBMC

HEAD = """record P: a, b: u32
record R:
	xs: u32[+]
	ps: P[+]
	ys: u32[+][+]
record Q:
	one: R
	many: R[+]

"""
WAYS = {                                                    # what is done to `r` in the innermost function
    "nothing": "pass", "write": "if i < r.xs.len: r.xs[i] = 7", "all": "for edit x in r.xs: x = 1", "add": "r.xs.add(1)", "cut": "if r.xs.len > 0: r.xs.cut(r.xs.len - 1)",
    "new": "r.xs = []", "copy": "r.xs = copy(r.xs)", "other": "r.xs = [1, 2]", "both": "r.xs = []\n\tfor _ in 0..<5: r.xs.add(3)", "field": "if i < r.ps.len: r.ps[i].b = 1",
    "part": "if i < r.ps.len: r.ps[i] = P()", "fewer": "if r.ps.len > 0: r.ps.cut(r.ps.len - 1)", "inside": "if i < r.ys.len: r.ys[i].add(1)", "gone": "if i < r.ys.len: r.ys[i] = []",
    "rows": "r.ys = []", "whole": "r = R()", "take": "var t = take(edit r.xs)\n\tif i > 5: r.xs = take(edit t)", "name": "edit xs = r.xs\n\tif i < xs.len: xs[i] = 2", "short": "edit xs = r.xs\n\tif xs.len > 1: xs.cut(1)",
    "piece": "poke(edit r.xs)", "list": "drop(edit r.xs)", "row": "if i < r.ys.len: drop(edit r.ys[i])", "rows too": "if i < r.ys.len: poke(edit r.ys[i])"}
CALLS = {                                                   # how the next one calls it
    "once": "{f}(edit r, i)", "twice": "{f}(edit r, i)\n\t{f}(edit r, i)", "if": "if i < 1: {f}(edit r, i)", "loop": "for k in 0..<i +% 1: {f}(edit r, k)",
    "while": "var k: u32 = 0\n\twhile k < 2:\n\t\t{f}(edit r, k)\n\t\tk += 1", "name": "edit s = r\n\t{f}(edit s, i)", "after": "r.xs.add(4)\n\t{f}(edit r, i)"}
SHOWS = {"xs": "r.xs", "ps": "r.ps", "ys": "r.ys", "row": "r.ys[0]"}


def programs(seed, all_of_them):
    """The way in the innermost function, and how the others call, from the inside to the outside."""
    deep = [(w, list(calls)) for n in range(3) for w, *calls in itertools.product(WAYS, *[CALLS] * n)]
    few, many = [x for x in deep if len(x[1]) < 2], [x for x in deep if len(x[1]) == 2]
    return few + (many if all_of_them else random.Random(seed).sample(many, 30))


def text(programs):
    body, names = [HEAD, "fn poke(edit xs: u32[]):\n\tif xs.len > 0: xs[0] = 5\n\nfn drop(edit xs: u32[+]):\n\tif xs.len > 0: xs.cut(xs.len - 1)\n\n"], {}

    def made(w, calls):
        key = w, *calls
        if key not in names:
            inner = made(w, calls[:-1]) if calls else None
            names[key] = f"f{len(names)}"
            body.append(f"fn {names[key]}(edit r: R, i: u32):\n\t{CALLS[calls[-1]].format(f=inner) if calls else WAYS[w]}\n\n")
        return names[key]
    for n, (w, calls) in enumerate(programs):
        f = made(w, calls)
        for s, xs in SHOWS.items():
            needs = "r.ys.len > 0 and " * (s == "row") + f"i < {xs}.len"
            first = "\n\tassert r.ys.len > 0" if s == "row" else ""
            body.append(f"fn q{n}_{s}(edit r: R, i: u32):\n\tneeds {needs}\n\t{f}(edit r, i){first}\n\tassert i < {xs}.len\n\n")
        body.append(f"""pub fn t{n}(many, i: u32) -> u32:
	var r = R()
	for k in 0..<many:
		r.xs.add(k)
		r.ps.add(P())
		r.ys.add([1, 2, 3])
	{f}(edit r, i)
	let row = r.ys.len > 0
	return u32(i < r.xs.len) | u32(i < r.ps.len) << 1 | u32(i < r.ys.len) << 2 | u32((r.ys[0].len if row else 0) > i) << 3

""")
    return "".join(body)


def runs(path, many):
    """What of each program is still there in all runs in which it was there before."""
    out = path.with_suffix(".dylib")
    done = sp.run([sys.executable, "-B", HERE.parent / "laser.py", "build", path, "-o", out], capture_output=True, text=True)
    if done.returncode:
        sys.exit(done.stdout + done.stderr)
    lib, gone = ctypes.CDLL(str(out)), set()
    for n in range(many):
        f = getattr(lib, f"t{n}")
        for size in range(1, 5):
            for i in range(size):
                got = f(size, i)
                gone |= {(n, s) for b, s in enumerate(SHOWS) if not got >> b & 1 and (s != "row" or i < 3)}
    return gone


def shown(path):
    """The questions that the prover answers with yes."""
    x = stops.look(CBMC, path, set(re.findall(r"^fn (q\w+)", path.read_text(), re.M)), (), 60)
    if x.g.errors:
        sys.exit("\n".join(f"{x.g.where(e.at)} {e.what}" for e in x.g.errors))
    return {(int(m[1]), m[2]) for n, got in x.got.items() if (m := re.fullmatch(r"q(\d+)_(\w+)", n)) and isinstance(got, dict) and not got["open"] and got["back"]}


def main():
    seed = next((int(a) for a in sys.argv[1:] if a.isdigit()), 1)
    all_of_them = programs(seed, "--all" in sys.argv)
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "lengths.lsr")
        path.write_text(text(all_of_them))
        gone = runs(path, len(all_of_them))
        if "--plant" in sys.argv:
            old = stops.Proof.around
            stops.Proof.around = lambda self, t, c, all_of_it, *more: old(self, t, c, False if stops.listed(t) and all_of_it is True else all_of_it, *more)
        yes = shown(path)
    every, name = {(n, s) for n in range(len(all_of_them)) for s in SHOWS}, lambda k: f"{SHOWS[k[1]]} after {all_of_them[k[0]][0]}, called {', '.join(all_of_them[k[0]][1]) or 'directly'}"
    holes, stay = sorted(yes & gone), every - gone
    for k in holes[:10]:
        print("shown, and a run loses it:", name(k))
    print(f"{len(every)} questions about {len(all_of_them)} programs. {len(gone)} can fail, and {len(holes)} of these are called shown. Of the {len(stay)} others {len(yes & stay)} are shown")
    left = sorted(stay - yes)
    if "--open" in sys.argv:
        print("\n".join(f"open: {name(k)}" for k in left))
    if "--plant" in sys.argv:
        return not holes
    return bool(holes) or len(yes & stay) < 0.85 * len(stay)


if __name__ == "__main__":
    sys.exit(main())
