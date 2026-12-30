"""Does `stops` list every claim about a sum, or whatever else a loop over a list works out, that a run can break? python3 -B tests/sums.py [SEED FILES] [--plant [WORD]]

Each random program has a few functions with one loop over a list: they add, mix, count, look for something, stop early, or draw on another function that needs
something. Some are asked by way of a small function that a question looks through, with a piece from anywhere or another number beside it. Other functions change a list and claim how what such
a function gives has changed. Many of those claims are wrong. They run, and each check that failed in a run has to be on the list of `stops`. With `--plant`, the prover believes something that isn't so, and this has to notice. LLP 0068.009."""
import random
import sys

import proves                                               # which finds the compiler as well
import folds
import points
import question
from folds import Fold, FoldsShown
from grows import changed

HEAD = """record Row:
	n: u32
	k: u32
sum Way: Up, Down, Flat
sum No: None, Two
fn less(x: u32) -> u32:
	needs x > 0
	gives result < x
	return x / 2
fn mixed(x, y: u32) -> u32:
	var h = x
	for i in 0..<y % 3: h = h *% 5 +% i
	return h
"""
T = {"u32": "x", "Row": "r.n"}


class Sums:
    many, seconds = 8, 12

    def __init__(self, r, k):
        self.r = r
        name, inner, gives, turn, wide = r.choice(self.folds)
        xs, p, v, w = r.choice(["xs", "xs", "xs", "xs[0..<n % (xs.len + 1)]", "xs[n % (xs.len + 1)..<xs.len]", "xs[min(q, xs.len)..<xs.len]"]), r.choice(["2", "p", "p", "q", "q"]), r.choice(["n", "n % 3", "0", "1"]), r.choice(["m", "m % 3", "0", "n"])
        self.inner = inner
        new = (lambda x: x) if inner == "u32" else (lambda x: f"Row(n: {x}, k: {r.choice([p, 'm % 3', '0'])})")
        at = r.choice(["i", "0", "j", "xs.len - 1"])
        by = r.choice([name, name, "v" + name, "v" + name, "w" + name])
        f = lambda s=xs, q=p: f"{by}({s}, {q})"
        L = [*([f"xs[{r.choice(['i', '0'])}] = {new('1')}"] if r.random() < 0.3 else []), f"let a = {f()}", f"let o = xs[{at}]", "let len = xs.len"]     # what was there before may be what it can't take
        ways = [[f"xs[{at}] = {new(v)}"], [f"xs[{at}] = {new(v)}"], [f"xs.add({new(v)})"], [f"xs.add({new(v)})"], [f"let _ = xs.pop() else: return 0"], ["xs.cut(j)"], ["if j < xs.len: let _ = xs.remove(j)"], [f"if xs.len > 1: xs.add(xs.remove({r.choice(['0', 'xs.len - 2', '1'])}))"], [f"xs.add_many(j, {new(v)})"], [f"xs[{at}] = xs[j]"], [f"xs.add(xs[{at}])"],
                ["clear(edit xs[0..<j])"], ["clear(edit xs[j..<xs.len])"], [f"for edit y in xs[j..<xs.len]: y = {new(w)}"], ["let t_ = xs[i]", "xs[i] = xs[j]", "xs[j] = t_"], ["pass"], [f"xs[{at}] = {new(v)}", f"xs[{at}] = o"], [f"edit e = xs[{at}]", f"e{'.n' * (inner == 'Row')} = {v}"],
                [f"xs[{at}].n = {v}" if inner == "Row" else f"xs[{at}] +%= 1"], [f"let q_ = copy(xs)", f"xs = [{new(v)}]", f"xs.add_all(q_[0..<q_.len])"], [f"xs.add_all(xs[0..<j])"],
                ["let _ = xs.pop() else: return 0", f"xs.add({new(v)})"], ["xs.cut(j)", f"xs.add({new(v)})"],
                *4 * [["if xs.len == 0: return 0", r.choice(["clear(edit xs[xs.len - 1..<xs.len])", f"xs.cut(xs.len - 1); xs.add_many(1, {new(v)})", f"for edit y in xs[xs.len - 1..<xs.len]: y = {new(w)}"])]]]        # one element, as if it were many
        way = r.choice(ways)
        last_one = way[0][:15] == "if xs.len == 0:"
        L += way
        if r.random() < 0.25 and not last_one:
            L += r.choice(ways)
        if r.random() < 0.4 and not last_one:
            L.append("q +%= 1")
        twin = r.random() < 0.3
        L[-len(L):0] = ["let was = copy(xs)"] if twin else []
        b = f(r.choice([xs, xs, "xs", "xs[0..<min(len, xs.len)]", "xs[0..<xs.len - 1]", "xs[j..<xs.len]"]), r.choice([p, p, p, "p +% 1"]))
        same = [f"{b} == a", f"{f()} == a", f"{f('xs[0..<j]')} == {f('xs[0..<j]')}", f"{b} == a or xs[{at}] != o"]
        if last_one:
            same = [f"{f(xs)} == a"] * 2                    # the sum up to there is the same, and nobody said that this one is
        elif twin:
            same = [*same[:2], *2 * [f"xs == was", f"xs != was", f"xs != was or {f('xs')} == {f('was')}", f"xs != was or {f('xs[0..<j]')} == {f('was[0..<j]')}", f"xs[0..<j] == was[0..<j]", f"xs == was or xs.len != was.len or xs[j] != was[j]"]]
        if gives in ("u32", "u64") and len(set(same)) > 1:
            wide_ = lambda x: f"u64({x})" if gives == "u64" else x
            e = lambda x: x if inner == "u32" else f"{x}.n"
            same += [f"{b} == a +% {wide_(e('xs[xs.len - 1]'))}", f"{b} == a -% {wide_(e('o'))} +% {wide_(e(f'xs[{at}]'))}", f"{b} == a -% {wide_(e('o'))}", f"{b} == a +% {wide_(v)}", f"{b} >= a", f"{f('xs[0..<j]')} +% {f('xs[j..<xs.len]')} == {f('xs')}", f"{b} == 0", f"{b} <= xs.len",
                     f"{b} == a +% {wide_('j * ' + v if v in '01' else v)}", f"{b} == a +% 1"]
        if gives == "bool":
            same += [f"{b}", f"not {b}", f"{b} == (a and {f('xs[xs.len - 1..<xs.len]')})", f"{b} or not a", f"a or not {b}"]
        if gives == "f64":
            same += [f"{b} == a or a != a", f"{b} == {b}", f"{b} == a + 1", f"{b} >= a"]
        if turn and r.random() < 0.4 and not last_one:                       # the same loop once more, and what it knows on its way
            lead, lines, last = turn
            wrong = r.random() < 0.3
            L = [*lead, f"let len = xs.len", f"for i{'' if inner else ''}_ in 0..<xs.len:", f"\tkeep {self.now(last, name, 'xs[0..<i_]')}", *["\t" + x for x in lines], *(["\tif i_ == 1:", "\t\t" + r.choice([x for x in lines if x[0] != "l"] or ["pass"]).strip()] if wrong else []), f"assert {self.now(last, name, 'xs')}"]
            L = [x.replace("PP", p) for x in L]
        elif r.random() < 0.3:                              # twice about one list, from another place or with another number beside it. What is said of one of them isn't so of the other
            one, two = f(xs, p), f(*r.choice([("xs[j..<xs.len]", p), ("xs[min(1, xs.len)..<xs.len]", p), ("xs[j..<j]", p), (xs, "p +% 1"), (xs, r.choice(["3", "q", "m"]))]))
            L += [f"let c_ = {one}", f"let d_ = {two}", f"assert {r.choice(['c_ == d_', 'c_ == d_', r.choice(same), 'm > 4', f'c_ == {f(xs, p)} and i == j'])}"]
        else:
            L += [f"assert {x}" for x in r.sample(same, 2)]
        L = ["var q = p", *(y for x in L for y in x.split("; "))]
        self.lines = [f"fn f{k}(edit xs: {inner}[+], i, j, n, m, p: u32) -> u32:", "\tif i >= xs.len or j >= xs.len or xs.len > 20 or n > 100 or m > 100: return 0", *("\t" + x for x in L), "\treturn 0"]
        self.law = [f"law r{k}(edit xs: {inner}[+], i, j, n, m, p: u32):", f"\tlet x = f{k}(edit xs, i % 4, j % 4, n % 7, m % 7, p % 5)"]

    def now(self, last, name, xs):
        return f"{last} == {name}({xs}, PP)"


def fold(r, k):
    """A function with one loop, what it goes over, what it gives, and its loop again for somebody else."""
    inner = r.choice(["u32", "u32", "Row"])
    x = "x" if inner == "u32" else "x.n"
    by = r.random() < 0.2
    P = "p"
    val = r.choice([x, x, x, "1", "2", f"{x} *% {P}", f"mixed({x}, {P})", f"{x} % 3"] + (["x.k"] if inner == "Row" else []) + (["i"] if by else []) + ([f"less({x} + 1)"] if r.random() < 0.5 else []))
    cond = r.choice([f"{x} == {P}", f"{x} > {P}", f"{x} % 2 == 0", "x.k == p" if inner == "Row" else f"{x} != 0", *(["i > 1"] if by else [])])
    kind = r.choice(["sum", "sum", "sum", "sum", "mix", "mix", "find", "all", "all", "state", "real", "two", "first", "needs", "needs"])
    head = f"for x{', i' if by else ''} in xs:"
    again, last, gives = None, None, "u32"
    if kind == "sum":
        gives = r.choice(["u32", "u64"])
        val = f"u64({val})" if gives == "u64" else val
        op = r.choice(["+%=", "+%=", "-%=", "+="]) if gives == "u64" or val in ("1", "2") else r.choice(["+%=", "+%=", "-%="])
        start = r.choice(["0", "0", "0", "5", "p" if gives == "u32" else "u64(p)"])
        loop = r.choice([[f"s {op} {val}"], [f"if {cond}: s {op} {val}"], [f"if {cond}: continue", f"s {op} {val}"]])
        body, end = [f"var s: {gives} = {start}"], r.choice(["s", "s", "s +% 1", "s if xs.len > 0 else 0"])
        last = "s" if end == "s" and not any("continue" in y for y in loop) else None
    elif kind == "mix":
        loop, body, end = r.choice([[f"s = s *% 31 +% {val}"], [f"if {cond}: s = s *% 3 +% {val}"], [f"s = max(s, {val})"], [f"s = (s ^ {val}) +% 1"]]), [f"var s: u32 = {r.choice(['0', '1', 'p'])}"], "s"
        last = "s"
    elif kind == "find":
        gives, loop, body, end = "bool", [f"if {cond}: return true"], [], "false"
    elif kind == "all":
        gives, loop, body, end = "bool", [f"if {cond}: continue", f"return {r.choice(['false', 'false', f'{x} == 1'])}"], [], "true"
    elif kind == "state":
        gives, loop, body, end = "bool", ["match w:", f"\tUp: w = Way.Down if {cond} else Way.Up", f"\tDown: w = {r.choice(['Way.Flat', 'Way.Up'])}", f"\tFlat: {r.choice(['w = Way.Up', 'pass', 'break'])}"], ["var w = Way.Up"], "w == Way.Up"
    elif kind == "real":
        gives, loop, body, end = "f64", [r.choice([f"s += f64({x})", f"s = s * 0.5 + f64({x})", f"s /= f64({x})"])], ["var s: f64 = 0"], "s"
        last = None
    elif kind == "two":
        loop, body, end = [r.choice([f"if {cond}: a_ +%= 1", f"a_ +%= {val}"]), r.choice([f"b_ = max(b_, a_)", f"b_ +%= {val}", f"if a_ > 3: break"])], ["var a_: u32 = 0", "var b_: u32 = 1"], r.choice(["a_ +% b_", "a_", "b_"])
    elif kind == "first":
        loop, body, end = [f"if {cond}: break", "at += 1"], ["var at: u32 = 0"], r.choice(["at", "at if at < xs.len else 77"])
    else:
        loop, body, end = [r.choice([f"s +%= less({x} +% 1) if {x} < 100 else 0", f"if {x} > 0: s +%= less({x})", f"s +%= less({x})", f"s +%= less({x})"])], ["var s: u32 = 0"], "s"
    if last and not by:
        again = ([y.replace("p", "PP") if y.endswith((" p", "(p)")) else y for y in body], [f"let x = xs[i_]", *[y.replace(", p)", ", PP)").replace("== p", "== PP").replace("> p", "> PP").replace("*% p", "*% PP") for y in loop]], last)
    lines = [f"fn t{k}(xs: {inner}[], p: u32) -> {gives}:", *("\t" + y for y in body), "\t" + head, *("\t\t" + y for y in loop), f"\treturn {end}"]
    some = r.choice(["xs[min(1, xs.len)..<xs.len]", "xs[min(p, xs.len)..<xs.len]", "xs[0..<xs.len / 2]"])
    lines += [f"fn vt{k}(xs: {inner}[], p: u32) -> {gives}: return t{k}(xs, {r.choice(['p', 'p', 'p +% 1'])})", f"fn wt{k}(xs: {inner}[], p: u32) -> {gives}: return t{k}({some}, p)"]
    return (f"t{k}", inner, gives, again, None), lines


def one(job):
    seed, plant = job
    if plant and seed == 1 and (bad := proves.fixed(plant, PLANTS, "equal.lsr")):
        return seed, bad, (0,) * 6
    r = random.Random(seed * 7919)
    made = [fold(r, k) for k in range(5)]
    maker = type("Sums", (Sums,), {"folds": [m[0] for m in made], "head": HEAD + "\n".join(x for m in made for x in m[1]) + "\n"})
    return proves.one(job, maker, PLANTS)


def plant_text(old, new):
    """Another C text in what folds.py says."""
    job = changed(folds, "folding", (old, new))

    def both():
        job()
        question.folding = folds.folding                    # which has its own name for it
    return both


def plant_equal():
    points.PLACES["equal"] = "return 1;"


PLANTS = {
    "a write leaves a sum as it was": plant_text("(v->fo${j}_{m}[k] - was.{m} + new.{m})", "(v->fo${j}_{m}[k])"),
    "a write only adds to a sum": plant_text("- was.{m} + new.{m}", "+ new.{m}"),
    "a write is no part of the turn after it": plant_text("<= i && i < P_{n}[k]", "<= i && i + 1 < P_{n}[k]"),
    "what is added at the end changes nothing": plant_text("(P_{n}[k] <= lo || lo + n <= FO_FIRST{j})", "(P_{n}[k] <= lo + 1 || lo + n <= FO_FIRST{j})"),
    "what is added at the end adds nothing to a sum": plant_text("(P_{n}[k] <= lo) r->", "(P_{n}[k] <= lo + 1) r->"),
    "a turn that fails a check is believed": plant_text("+ SOFT +", '+ SOFT.replace("BROKEN || ", "") +'),
    "other arguments give the same": plant_text("bool same = {same};", "bool same = first == FO_FIRST{j};"),
    "a piece that begins elsewhere gives the same": plant_text('f"first == FO_FIRST{j}", ', '"1", '),
    "a sum of a piece begins at the first of all": changed(FoldsShown, "folded", ('if f.adds and start != "0":', "if 0:")),
    "two lists that are equally long are equal": plant_equal,
    "a turn starts with what it ends with": changed(FoldsShown, "folded", ("had_ = {{ {has(back)} }}", "had_ = {{ {has(at)} }}")),
    "a loop that is left early goes on": changed(Fold, "__init__", ('*(done(0, value(was)) if ways else [])', "*[]")),
    "what is only taken from is a sum too": plant_text("if f.adds else f", "if 1 else f"),
}

if __name__ == "__main__":
    sys.exit(proves.main(PLANTS, one))
