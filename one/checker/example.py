"""Writes example.lsrr: a loop, as somebody might write it and as a planner might change it, with its certificate. The certificate is worked out by following both, as a planner would."""
from pathlib import Path
NONE = 255
def op(kind, d=0, a=0, b=0, off=0, to=0, c=0): return dict(kind=kind, d=d, a=a, b=b, off=off, to=to, c=c)
MINUS = (1 << 64) - 1
OLD = [op("Load", 3, 1), op("Plus", 3, 3, 4), op("Store", a=1, b=3), op("Load", 5, 1), op("Load", 6, 1, off=1), op("Store", a=2, b=5, off=2), op("Load", 6, 1, off=1),
       op("Call", 7, 5), op("Set", 6, c=MINUS), op("Plus", 0, 0, 6), op("Branch", a=0, to=0), op("End")]
NEW = [op("Pay", c=11), op("Guard", a=1, b=2), op("Load", 3, 1), op("Plus", 3, 3, 4), op("Store", a=1, b=3), op("Load", 6, 1, off=1), op("Store", a=1, b=3, off=2),
       op("Call", 7, 3), op("Set", 6, c=MINUS), op("Plus", 0, 0, 6), op("Copy", 5, 3), op("Copy", 2, 1), op("Branch", a=0, to=0), op("Pay", c=1), op("End")]
# who moves, what each register is at afterwards if that isn't what follows from the step, and what is known then
E, F, G = (NONE, 0, NONE), (1, 0, 3), (1, 1, 6)
WAY = [("New", {}, (E, E)), ("New", {2: 1}, (E, E)), ("Both", {}, (F, E)), ("Both", {}, (E, E)), ("Both", {}, (F, E)), ("Old", {5: 3}, (F, E)), ("Both", {}, (F, G)), ("Both", {}, (F, G)), ("Old", {6: 6}, (F, G)),
       ("Both", {}, (E, E)), ("Both", {}, (E, E)), ("Both", {}, (E, E)), ("New", {5: 5}, (E, E)), ("New", {2: 2}, (E, E)), ("Both", {}, (E, E)), ("New", {}, (E, E)), ("Both", {}, (E, E))]
def certificate():
    nodes, at, facts, i, j, paid = [], list(range(8)), (E, E), 0, 0, 0
    for k, (who, moved, then) in enumerate(WAY):
        nodes.append(dict(old=i, new=j, next=min(k + 1, len(WAY) - 1), other=0, who=who, paid=paid, at=list(at), facts=facts))
        if who != "New": i, paid = i + 1, paid - 1
        if who == "New" and NEW[j]["kind"] == "Pay": paid += NEW[j]["c"]
        if who != "Old": j += 1
        for r, p in moved.items(): at[r] = p
        facts = then
    return nodes
one = lambda x: "Op(" + ", ".join(f"{k}: {'Kind.' * (k == 'kind')}{v}" for k, v in x.items()) + ")"
fact = lambda f: f"Fact(base: {f[0]}, off: {f[1]}, val: {f[2]})"
node = lambda n: f"Node(old: {n['old']}, new: {n['new']}, next: {n['next']}, other: {n['other']}, who: Who.{n['who']}, paid: {n['paid']}, at: [{', '.join(map(str, n['at']))}], facts: [{', '.join(map(fact, n['facts']))}])"
rows = lambda name, t, xs, f: f"const {name}: {t}[{len(xs)}] = [\n" + "".join(f"\t{f(x)},\n" for x in xs) + "]\n"
if __name__ == "__main__":
    Path(__file__).with_name("example.lsrr").write_text("// Written by example.py\nuse checker\n" + rows("OLD", "Op", OLD, one) + rows("NEW", "Op", NEW, one) + rows("NODES", "Node", certificate(), node) + Path(__file__).with_name("laws.txt").read_text())
