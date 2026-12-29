"""Takes one test out of the checker at a time, and asks if one step can still be shown. It never may. weaker.py [FIRST [LAST]]"""
import re, subprocess as sp, sys, tempfile
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
HERE = Path(__file__).resolve().parent
LASER = HERE.parent.parent / "r" / "laser.py"
TEXT = (HERE / "checker.lsrr").read_text()
MOVES = {"New": "new_moves", "Old": "old_moves", "Both": "both_move"}
# what is taken out, what stands there then, and for which kind of step that has to show
WEAKER = [
    ("p == c.p if r == c.d else", "p != NONE if r == c.d else", "Both Load"), ("p == was.at[r] and p != c.w or", "p == was.at[r] or", "New Set"), ("p == was.at[r] and p != c.w or", "p != c.w or", "Both Store"),
    ("was.at[r] == c.from and p == c.to", "p == c.to", "New Copy"), ("c.from != NONE and ", "", "New Set"), ("f.base == g.base and f.off == g.off", "f.off == g.off", "Both Set"), ("f.base == g.base and f.off == g.off", "f.base == g.base", "Both Set"),
    (" and f.val == g.val", "", "Both Set"), ("q.kind == Kind.Load and q.a != q.d or", "q.kind == Kind.Load or", "Both Load"), (" and g.base == q.a and g.off == q.off and g.val ==", " and g.base == q.a and g.val ==", "Both Store"),
    (" and g.base == q.a and g.off == q.off and g.val ==", " and g.off == q.off and g.val ==", "Both Store"), (" and g.val == (q.d if q.kind == Kind.Load else q.b): return true", ": return true", "Both Store"),
    ("g.base == w or g.val == w or", "g.val == w or", "Both Set"), ("g.base == w or g.val == w or", "g.base == w or", "Both Set"), (" or moves and q.kind == Kind.Call: return false", ": return false", "Both Call"),
    ("(g.base != q.a or g.off == q.off)", "g.off == q.off", "Both Store"), ("(g.base != q.a or g.off == q.off)", "g.base != q.a", "Both Store"), ("q.kind != Kind.Guard or g.base", "g.base", "New Set"),
    ("kept(was, now, 3, c) and ", "", "Both Copy"), ("outlives(was, now.facts[1], q, moves, c.w)", "true", "Both Copy"), ("o.kind != q.kind or ", "", "Both Copy"), ("n.at[o.a] != q.a", "false", "Both Copy"),
    ("n.at[o.b] != q.b", "false", "Both Store"), ("o.c == q.c", "true", "Both Set"), ("o.off == q.off)", "true)", "Both Load"), ("n.facts[0].base == n.at[o.a] and n.facts[0].off == o.off", "n.facts[0].base == n.at[o.a]", "Old Load"),
    ("n.facts[1].base == n.at[o.a] and n.facts[1].off == o.off", "n.facts[1].off == o.off", "Old Load"), ("or n.paid == 0: return false\n			if o.kind == Kind.End", ": return false\n			if o.kind == Kind.End", "Both Copy"),
    ("return n.paid == 1", "return true", "Both End"), ("x.old != n.old +% 1 or x.new", "x.new", "Both Copy"), ("or x.new != n.new +% 1 or x.paid", "or x.paid", "Both Copy"), ("or x.paid != n.paid - 1 or", "or", "Both Copy"),
    ("y.old == o.to and ", "", "Both Branch"), ("y.new == q.to and ", "", "Both Branch"), ("y.paid == n.paid - 1 and ", "", "Both Branch"), ("leads(n, y, q, c, true)", "true", "Both Branch"),
    ("x.old == n.old +% 1 and x.new == n.new and", "x.old == n.old +% 1 and", "Old Copy"), ("whole(n) and q.c <= 0xffff", "q.c <= 0xffff", "New Pay"), ("x.paid == n.paid + u32(q.c) and", "x.paid >= n.paid and", "New Pay"),
    ("if q.kind == Kind.Guard: return whole(n) and", "if q.kind == Kind.Guard: return", "New Guard"), ("n.at[4] != NONE and ", "", "New Guard"), ("q.a if q.kind == Kind.Copy else NONE", "q.a", "New Set"),
]


def tried(k):
    a, b, kind = WEAKER[k]
    who, what = kind.split()
    if TEXT.count(a) != 1:
        return k, f"stands there {TEXT.count(a)} times: {a}"
    case = f"	needs n.who == Who.{who}\n"
    assert TEXT.count(case) == 1
    text = TEXT.replace(a, b).replace(case, case + f"	needs {'q' if who == 'New' else 'o'}.kind == Kind.{what}\n")
    with tempfile.TemporaryDirectory() as d:
        Path(d, "c.lsrr").write_text(text)
        done = sp.run([sys.executable, "-B", LASER, "stops", "c.lsrr", MOVES[who], "fine", "--seconds", "60", "--jobs", "1"], cwd=d, capture_output=True, text=True)
    out = done.stdout + done.stderr
    open_ = re.findall(r"^ +c\.lsrr:\d+: (.*)", out, re.M)
    if done.returncode == 1 and any("no answer" not in x for x in open_):
        return k, ""
    return k, f"still shown: {a}" if done.returncode == 0 else f"{'nobody knows' if open_ else out[:200]}: {a}"


if __name__ == "__main__":
    first, last = (int(sys.argv[1]) if sys.argv[1:] else 0), (int(sys.argv[2]) if sys.argv[2:] else len(WEAKER))
    with ThreadPoolExecutor(6) as pool:
        bad = [(k, why) for k, why in pool.map(tried, range(first, min(last, len(WEAKER)))) if why]
    print(*(f"{k}: {why}" for k, why in bad), sep="\n")
    print(f"{min(last, len(WEAKER)) - first - len(bad)} of {min(last, len(WEAKER)) - first} weaker checkers are found out")
    sys.exit(bool(bad))
