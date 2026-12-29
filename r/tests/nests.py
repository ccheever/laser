"""Random calls in calls that change the same thing, each against its form with `let` (LLP 0068.019): what is no `edit` is worked out from left to right, and what is lent to `edit` is looked up when the call begins.
nests.py SEED PROGRAMS [--prove]. For each there is also a wrong form, in which one call looks at what was there before. Most of those have to be noticed, or the laws say nothing."""
import random
import re
import subprocess
import sys
import tempfile
from pathlib import Path

LASER = Path(__file__).parent.parent / "laser.py"
HEAD = """record Inner:
	k: u32
	b: u32[+]
record G:
	a: u32[+]
	n: u32
	in: Inner
fn all_of_it(edit g: G, x: u32) -> u32:
	g.a.add(x)
	g.n = g.n *% 3 +% x
	g.in.k +%= g.n
	return g.n +% g.a.len
fn inside(edit i: Inner, x, y: u32) -> u32:
	i.b.add(x -% y)
	i.k = i.k *% 5 +% x
	return i.k +% y
fn at_the_end(x: u32, edit g: G) -> u32:
	g.n = g.n *% 7 +% x
	if g.a.len > 0: g.a[0] +%= g.n
	return g.n
fn elements(edit a: u32[], x: u32) -> u32:
	for edit y in a: y = y *% 3 +% x
	return a[0] +% x if a.len > 0 else x
fn a_word(edit w: u32, x: u32) -> u32:
	w = w *% 9 +% x
	return w ^ x
fn two_of_them(edit i: Inner, x: u32, edit a: u32[+], y: u32) -> u32:
	i.k = i.k *% 11 +% x
	a.add(i.k +% y)
	return i.k +% a.len
"""
TOUCHES = {"all_of_it": ("h.n", "h.a.len", "h.in.k"), "inside": ("h.in.k", "h.in.b.len"), "at_the_end": ("h.n",), "elements": (), "a_word": ("h.n",), "two_of_them": ("h.in.k", "h.a.len")}
CALLS = {"all_of_it": ["edit g", 0], "inside": ["edit g.in", 0, 0], "at_the_end": [0, "edit g"], "elements": ["edit g.a", 0], "a_word": ["edit g.n", 0], "two_of_them": ["edit g.in", 0, "edit g.a", 0]}


class Program:
    def __init__(self, r):
        self.r, self.lines, self.n = r, [], 0

    def tree(self, depth):
        r = self.r
        if depth and r.random() < 0.75:
            f = r.choice(list(CALLS))
            return "call", f, [a or self.tree(depth - 1) for a in CALLS[f]]
        if depth and r.random() < 0.4:
            return "+", self.tree(depth - 1), self.tree(depth - 1)
        return "leaf", r.choice(["x", "g.n", "g.in.k", "g.a.len", "g.in.b.len", str(r.randrange(9))])

    def text(self, e):
        if e[0] == "leaf":
            return e[1]
        if e[0] == "+":
            return f"({self.text(e[1])} +% {self.text(e[2])})"
        return f"{e[1]}({', '.join(a if isinstance(a, str) else self.text(a) for a in e[2])})"

    def let(self, c):
        self.n += 1
        self.lines.append(f"let t{self.n} = {c}")
        return f"t{self.n}"

    def slowly(self, e):
        """The same with a name for each step, on `h`."""
        if e[0] == "leaf":
            return self.let(re.sub(r"\bg\b", "h", e[1])) if e[1][0] == "g" else e[1]
        if e[0] == "+":
            return self.let(f"{self.slowly(e[1])} +% {self.slowly(e[2])}")
        got = [a if isinstance(a, str) else self.slowly(a) for a in e[2]]
        return self.let(re.sub(r"\bg\b", "h", f"{e[1]}({', '.join(got)})"))


def law(r, k):
    while True:
        p = Program(r)
        e = p.tree(3)
        if e[0] == "call" and any(a[0] == "call" for a in e[2] if not isinstance(a, str)):
            break
    last = p.slowly(e)
    wrong = list(p.lines)                                   # a place that is looked at one step too early
    reads = [i for i, x in enumerate(wrong) if re.fullmatch(r"let t\d+ = h[\w.]+", x) and i and "(" in wrong[i - 1] and x.split(" = ")[1] in TOUCHES[re.split(r"[ (]", wrong[i - 1])[3]]]
    planted = bool(reads)
    if planted:
        i = r.choice(reads)
        wrong[i - 1], wrong[i] = wrong[i], wrong[i - 1]
    one = lambda name, lines: f"law {name}(edit g: G, x: u32):\n\tvar h = copy(g)\n\tlet r = {p.text(e)}\n" + "".join(f"\t{x}\n" for x in lines) + f"\tassert r == {last} and g == h\n"
    return one(f"right{k}", p.lines) + (one(f"wrong{k}", wrong) if planted else ""), planted


def main():
    seed, many = int(sys.argv[1]), int(sys.argv[2])
    r, bad, noticed, planted = random.Random(seed), 0, 0, 0
    for start in range(0, many, 25):
        laws, count = [], min(25, many - start)
        for k in range(count):
            text, was = law(r, k)
            laws.append(text)
            planted += was
        with tempfile.TemporaryDirectory() as d:
            Path(d, "it.lsrr").write_text(HEAD + "".join(laws))
            how = ["check", "it.lsrr", "--seconds", "4"] if "--prove" in sys.argv else ["ask", "it.lsrr", "--seconds", "0.02"]
            done = subprocess.run([sys.executable, "-B", LASER, *how], cwd=d, capture_output=True, text=True, timeout=600, env={**__import__("os").environ, "LASER_CACHE": d})
        said = dict(re.findall(r"^((?:right|wrong)\d+): (.*)", done.stdout, re.M))
        if len([x for x in said if x[0] == "r"]) != count:
            bad += 1
            print("\n".join((done.stdout + done.stderr).splitlines()[:5]))
            print(HEAD + "".join(laws))
        for name, x in said.items():
            if name[0] == "r" and "the assert is false, " in x or name[0] == "w" and x.startswith("proved"):
                bad += 1
                print(seed, start, name, x, "\n", laws[int(name[5:])])
            noticed += name[0] == "w" and "the assert is false, " in x
    print(f"{many} programs, {bad} not as with `let`; {noticed} of {planted} wrong forms noticed")
    return bad > 0 or noticed < planted * 0.7


if __name__ == "__main__":
    sys.exit(main())
