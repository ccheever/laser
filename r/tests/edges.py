"""Loops whose numbers come to the edge of their word: what is built has to stop where the plain turns stop, and nowhere else. python3 -B tests/edges.py

Random programs hardly ever begin a sum at exactly a quarter of what its word can hold. Somebody who looked for that found two wrong programs in it on 2026-12-23."""
import os
import random
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from itertools import permutations
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent / "laser.py"
SUM = """pub fn f(xs: {of}[], from: {t}) -> {t}:
	var s: {t} = from
	for i in 0..<xs.len:
		assert xs[i] != 7
		s {sign}= {add}
	return s
fn main():
	var xs: {of}[+]
	xs.add_many({n}, {x})
	note "s", f(xs, {start})
"""
INDEX = """pub fn f(xs: u8[], edit out: u8[]):
	let n = {t}(xs.len)
	for i in 0..<n:
		assert xs[i] != 7
		let a = {e}
		out[i] = xs[i] +% u8(a & 127)
fn main():
	var xs: u8[+]
	var out: u8[+]
	xs.add_many({n}, 1)
	out.add_many({n}, 0)
	f(xs, edit out)
	var s: u32 = 0
	for x in out: s = s *% 31 +% x
	note "s", s
"""


def programs():
    for t, bits, steps in ("i32", 32, ((1 << 17, 1 << 13), (1 << 16, 1 << 14))), ("i64", 64, ((1 << 48, 1 << 14),)):
        for add, n in steps:
            for start in (1 << bits - 2) - 1, 1 << bits - 2, (1 << bits - 2) + 1:
                for sign, at in ("+", start), ("-", -start), ("-", -start - 1):
                    yield SUM.format(of="u32", t=t, sign=sign, add=add, n=n, x=0, start=at)
    for t, most in ("u8", 255), ("u16", 65535), ("i8", 127), ("i16", 32767), ("u32", (1 << 32) - 1):
        of = "i32" if t[0] == "i" else "u32"
        for start in 0, most // 4 + 1, most - 100, most - 99:
            yield SUM.format(of=of, t=t, sign="+", add=f"{t}(xs[i])", n=100, x=1, start=start)
        if t[0] == "i":
            for start in 99 - most, 98 - most:
                yield SUM.format(of=of, t=t, sign="+", add=f"{t}(xs[i])", n=100, x=-1, start=start)
    for e in "(i + 200) + 200", "(i + 100) + 100", "(i + 255) + 1", "(i + 200) - 200", "(i + 199) + 1", "i * 2", "255 - i":
        for n in 32, 55, 56, 57, 128, 129:
            yield INDEX.format(t="u8", e=e, n=n)
    for e in "(i + 65000) + 536", "(i + 65000) + 400", "(i + 65535) + 1", "i * 512":
        for n in 64, 128, 129, 136, 137:
            yield INDEX.format(t="u16", e=e, n=n)



def constants():
    """Each operator with two numbers that are known while compiling, many loops in one program."""
    for t, least, most in ("i32", -(1 << 31), (1 << 31) - 1), ("i64", -(1 << 63), (1 << 63) - 1), ("u8", 0, 255):
        some = [x for x in (least, least + 1, -1, 0, 1, 2, 31, most) if least <= x <= most]
        loops = [(f"{a}", op, f"{b}") for op in ("+", "-", "*", "/", "%", "<<", ">>", "+%", "*%") for a in some for b in some if op not in ("<<", ">>") or 0 <= b < 70]
        for part in range(0, len(loops), 250):
            text, calls = "", ""
            for k, (a, op, b) in enumerate(loops[part:part + 250]):
                of, fails = "u32" if op in ("<<", ">>") else t, " else:\n\t\t\tout[i] = 77\n\t\t\tcontinue" if op[1:] != "%" else ""      # what goes round never fails
                text += f"pub fn f{k}(xs: {t}[], edit out: {t}[]):\n\tfor i in 0..<xs.len:\n\t\tassert xs[i] != 7\n\t\tlet a: {t} = {a}\n\t\tlet b: {of} = {b}\n\t\tlet r = a {op} b{fails}\n\t\tout[i] = xs[i] ^ r\n"
                calls += f"\tf{k}(xs, edit out)\n\tnote \"{a} {op} {b}\", out[3]\n"
            yield f"{text}fn main():\n\tvar xs: {t}[+]\n\tvar out: {t}[+]\n\txs.add_many(32, 5)\n\tout.add_many(32, 0)\n{calls}"


def orders():
    """What a turn still does after a part of a `let … else` has failed."""
    parts = {"d": "10 / ys[i]", "t": "(try g(xs[i]))", "b": "bump(edit n)", "c": "u32(u8(zs[i]))", "s": "(xs[i] - 5)"}
    text, calls = "sum Bad: Fail\nfn g(x: u32) -> u32 or Bad:\n\tif x == 9: return Bad.Fail\n\treturn x\nfn bump(edit n: u32) -> u32:\n\tn +%= 1\n\treturn 1\n", ""
    for k, some in enumerate([*permutations(parts, 2), *permutations(parts, 3)]):
        e = " + ".join(parts[x] for x in some)
        head = "xs: u32[], ys: u32[], zs: u32[], edit out: u32[]"
        if "t" in some:                                     # a function around it takes what `try` hands on
            inner, more = e.replace("[i]", ""), ", edit n: u32" * ("b" in some)
            text += f"fn h{k}(xs, ys, zs: u32{more}) -> u32 or Bad:\n\tlet r = {inner} else: return 99\n\treturn r\n"
            e = f"h{k}(xs[i], ys[i], zs[i]{', edit n' if more else ''})"
        text += f"pub fn f{k}({head}) -> u32:\n\tvar n: u32 = 0\n\tfor i in 0..<xs.len:\n\t\tassert xs[i] != 7\n\t\tlet r = {e} else:\n\t\t\tout[i] = 888\n\t\t\tcontinue\n\t\tout[i] = r\n\treturn n\n"
        calls += f"\tlet n{k} = f{k}(xs, ys, zs, edit out)\n\tnote \"n{k}\", n{k}\n\tnote \"s{k}\", mixed(out)\n"
    yield (f"{text}fn mixed(xs: u32[]) -> u32:\n\tvar h: u32 = 1\n\tfor x in xs: h = h *% 31 +% x\n\treturn h\nfn main():\n\tvar xs, ys, zs, out: u32[+]\n\tfor i in 0..<64:\n"
           f"\t\txs.add([9, 1, 6, 8][i % 4])\n\t\tys.add([0, 5][i / 4 % 2])\n\t\tzs.add([300, 3][i / 8 % 2])\n\t\tout.add(0)\n{calls}")


def leaves():
    """`try` in a part of a `let … else`: what it hands on goes past the `else`, wherever in the list it is, and the parts beside it may fail before it or after it."""
    text = HEAD_OF_LEAVES
    calls = ""
    for k, e in enumerate(("small(try pos(xs[i]))", "both(10 / (xs[i] - 1), try pos(ys[i]))", "both(try pos(ys[i]), 10 / (xs[i] - 1))", "both(10 / xs[i], try pos(ys[i]))", "both(try pos(ys[i]), 10 / xs[i])")):
        text += (f"fn f{k}(xs, ys: u32[], edit out: u32[]) -> u32 or Bad:\n\tneeds xs.len == ys.len and ys.len == out.len\n\tfor i in 0..<xs.len:\n\t\tlet v = {e} else:\n\t\t\tout[i] = 777\n\t\t\tcontinue\n"
                 f"\t\tout[i] = v\n\treturn 5\n")
        text += f"pub fn g{k}(xs, ys: u32[], edit out: u32[]) -> u32:\n\tlet n = f{k}(xs, ys, edit out) else: return 99\n\treturn n\n"
        calls += f"\t\tlet n{k} = g{k}(xs, ys, edit out)\n\t\tnote \"n{k}\", n{k}\n\t\tnote \"s{k}\", mixed(out)\n"
    yield text + "fn main():\n\tfor bad in [0, 1, 63, 64, 130, 199, 500]:\n\t\tvar xs, ys, out: u32[+]\n\t\tfor i in 0..<200:\n\t\t\txs.add([1, 0, 5, 200][i / 3 % 4])\n\t\t\tys.add(max(i % 7, u32(i == bad) * 1000))\n\t\t\tout.add(0)\n" + calls


HEAD_OF_LEAVES = """sum Bad: Neg, Big
fn pos(x: u32) -> u32 or Bad:
	if x > 900: return Bad.Neg
	return x + 1
fn small(x: u32) -> u32 or Bad:
	if x > 100: return Bad.Big
	return x * 2
fn both(a, b: u32) -> u32 or Bad:
	if a == b: return Bad.Big
	return a *% 100 +% b
fn mixed(xs: u32[]) -> u32:
	var h: u32 = 1
	for x in xs: h = h *% 31 +% x
	return h
"""


def one(folder, k, text):
    path, said = Path(folder, f"{k}.lsrr"), []
    path.write_text(text)
    for turns in {"LASER_TURNS": "1"}, {}:
        env = {**{x: y for x, y in os.environ.items() if x != "LASER_TURNS"}, "LASER_CACHE": f"{folder}/{k}{len(turns)}", **turns}
        done = sp.run([sys.executable, "-B", LASER, "run", path], capture_output=True, text=True, env=env)
        said.append((done.returncode, done.stdout + done.stderr[-200:]))
    if "pub fn g0" in text:                                 # a loop that the compiler broke at stays as it was, so only this tells
        shown = sp.run([sys.executable, "-B", LASER, "show", "--blocks", path], capture_output=True, text=True, env=env).stdout
        if "broke" in shown or "own_" not in shown:
            return shown
    if said[0] == said[1] and "note" in text and (said[0][0] in (0, 250) or "stopped" in said[0][1]):
        return ""
    a, b = (x[1].splitlines() for x in said)
    return f"{text if len(text) < 2000 else ''}\nplain, built: {[x for x in zip(a, b) if x[0] != x[1]][:6] or said}\n\n"


def reals():
    """Constants with a fraction, which the compiler works out, beside the same sums done by the processor, on numbers that nobody knows before."""
    rnd, text, law = random.Random(3), "", ""
    small = ["1e-45", "3e-45", "1.1754942e-38", "3e-30", "0.1", "0.3", "1", "3", "7.5", "16777216", "3", "10", "1e30", "3.4e38", "5e-324", "2.2e-308", "1e-160", "1e300", "0.0", "inf", "nan"]
    for k in range(300):
        t = rnd.choice(["f32", "f64"])
        a, b, c = (x if t == "f64" or x not in ("5e-324", "2.2e-308", "1e-160", "1e300") else "0.7" for x in rnd.choices(small, k=3))
        o, p, minus = rnd.choice("+-*/"), rnd.choice("+-*/"), rnd.choice(["", "-"])
        text += f"const K{k}: {t} = {minus}{a} {o} ({b} {p} {c})\n"
        law += f"\tassert alike(K{k}, {minus}seen_{t}({a}) {o} (seen_{t}({b}) {p} seen_{t}({c})))\n"
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "p.lsrr")
        path.write_text(text + "".join(f"fn seen_{t}(x: {t}) -> {t}:\n\tvar y = [x, 1]\n\treturn y[u32(is_nan(y[1]))]\n" for t in ("f32", "f64")) + "fn main():\n" + law + "\tlet done: u32 = 1\n\tnote \"all\", done\n")
        done = sp.run([sys.executable, "-B", LASER, "run", path], capture_output=True, text=True)
    return "" if done.returncode == 0 and "all" in done.stdout + done.stderr else f"constants with a fraction: {(done.stdout + done.stderr)[-300:]}\n"


def alone():
    """A loop whose text the checker can't read stays as it was written, says so, and takes none of the others with it."""
    sys.path.insert(0, str(LASER.parent))
    import laser, laws, own
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "p.lsrr")
        path.write_text("".join(f"pub fn f{k}(xs: u32[], edit ys: u32[]):\n\tassert xs.len == ys.len\n\tfor i in 0..<xs.len: ys[i] = xs[i] *% {k} +% 9\n" for k in range(3, 6)))
        g = laser.program(path)
        laws.library(g)
        good = [n for n in g.own if n in g.helpers and "define" not in g.helpers[n][:8]]
        g.own["bad"] = "turns 32 None\n", 7
        g.helpers.clear(), g.slow.clear()
        own.settle(g)
        kept = [n for n in good if "define" not in g.helpers[n][:8]]
    return "" if len(good) == 3 and kept == good and "doesn't take it" in g.slow.get(7, "") else f"one bad loop: {len(kept)} of {len(good)} others are left, and it says {g.slow}\n"


def main():
    with tempfile.TemporaryDirectory() as d, ThreadPoolExecutor(6) as pool:
        got = list(pool.map(lambda x: one(d, *x), enumerate([*programs(), *constants(), *orders(), *leaves()])))
    got += [alone(), reals()]
    print("".join(got), f"{sum(map(bool, got))} of {len(got)} programs at the edge of a word do something else than their plain turns", sep="")
    return any(got)


if __name__ == "__main__":
    __import__("checker").there()
    sys.exit(main())
