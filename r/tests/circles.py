"""Which functions call each other in a ring: `circle` in stops.py against its meaning, for random graphs of calls. Then what `stops` says of rings with a mistake in
them, of the whole file and of one function after the other. circles.py SEED GRAPHS"""
import random
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
from stops import Model


class Graph:
    """Only who calls whom, and what `under` and `circle` need beside that."""
    laws, under, circle = {}, Model.under, Model.circle

    def __init__(self, calls):
        self.calls, self.below, self.circles = calls, {}, {}

    def leads(self, name):
        return self.calls[name]


def reached(calls, name):
    out, todo = set(), [name]
    while todo:
        for m in calls[todo.pop()] - out:
            out.add(m)
            todo.append(m)
    return out


luck, bad, rings = random.Random(int(sys.argv[1])), 0, 0
for k in range(int(sys.argv[2])):
    n = luck.randint(1, 14)
    calls = {i: {j for j in range(n) if luck.random() < luck.choice((0.05, 0.1, 0.2))} for i in range(n)}
    g, order = Graph(calls), luck.sample(range(n), n)
    for i in order:                                         # in any order, because an answer is kept for all of a ring
        want = {m for m in reached(calls, i) if i in reached(calls, m)}
        rings += len(want) > 1
        if g.under(i) != reached(calls, i) or g.circle(i) != want:
            bad += 1
            print(f"graph {k}, {i}: {sorted(g.circle(i))}, and it should be {sorted(want)}\n  {calls}")
print(f"{sys.argv[2]} graphs, {rings} times somebody in a ring of several, {bad} wrong")


def ring(name, many, bad=None, falls=False):
    """So many functions, each calls the next one. `bad` gives a number that may be too large, and `falls` says that a number gets smaller on the way."""
    def one(i):
        to = f"{name}{(i + 1) % many}"
        step = "n - 1" if falls else "n / 2" if i == 1 else "n"
        return f"fn {name}{i}(n: {'u8' if falls else 'u32'}, x: u8) -> u8: return x if n {'== 0' if falls else '& 1 == 0'} else {to}({step}, {'200 - x' if i == bad else 'x'})"
    return [one(i) for i in range(many)]


FALSE = ["fn small0(n: u8) -> u8:", "\tgives result < 10", "\treturn 0 if n == 0 else min(n, 10) if n > 99 else small1(n - 1)",         # it may be 10
         "fn small1(n: u8) -> u8:", "\tgives result < 10", "\treturn 0 if n == 0 else small0(n - 1)"]
TOLD = "no check but one"
# Its text, whom to ask, and what has to be said of each. Nobody may be called fine if anything is open.
CASES = [(ring("a", 4, bad=2), "a0 a1 a2 a3", {"a2": "does not fit"}, "does not end within"), (ring("b", 10, bad=7), "b0 b6 b7 b8", {"b7": "does not fit"}, TOLD),
         (ring("c", 40, bad=33), "c0 c32 c33 c34", {"c33": "does not fit"}, TOLD), (ring("d", 2), "d0 d1", {}, "does not end within"), (ring("e", 12), "e0 e1 e11", {}, TOLD),
         (FALSE, "small0 small1", {"small0": "not what it gives"}, "stands on what small0 gives"), (ring("f", 5, falls=True), "f0 f4", {}, None), (ring("g", 40, falls=True), "g0 g39", {}, TOLD)]


def asked(job):
    text, name, want, fine = job
    with tempfile.TemporaryDirectory() as d:
        p = Path(d, "ring.lsrr")
        p.write_text("\n".join(text) + "\n")
        done = sp.run([sys.executable, "-B", str(Path(__file__).resolve().parents[1] / "laser.py"), "stops", str(p), *name, "--seconds", "20"], capture_output=True, text=True)
    out = done.stdout + done.stderr
    closed = re.search(r"(\d+) of (\d+) functions fail no check", out)
    ok = closed and all(w in out for w in want) and (done.returncode == 0) == fine and (closed[1] == closed[2]) == fine
    return "" if ok else f"{text[0][:30]} {' '.join(name) or 'all'}: this should say {want}{'' if fine else ', and not that all is fine'}\n{out}"


jobs = []
for text, names, wrong, else_ in CASES:
    for n in names.split():
        promise = else_ and else_.startswith("stands") and n not in wrong
        jobs.append((text, [n], [wrong.get(n) or else_] if n in wrong or else_ else [], else_ is None or promise))
    ends_ = else_ is None or text[0].startswith("fn g")      # who asks about all of them learns that these end
    jobs.append((text, [], list(wrong.values()) or [else_] * (not ends_), ends_))
with ThreadPoolExecutor(4) as pool:
    wrong = [x for x in pool.map(asked, jobs) if x]
print(*wrong, sep="\n", end="\n" * bool(wrong))
print(f"{len(jobs)} questions about rings, {len(wrong)} answered wrongly")
sys.exit(bool(bad or not rings or wrong))
