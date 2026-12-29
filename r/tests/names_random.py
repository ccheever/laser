"""Random programs of several files that call the same things the same: does each word mean what the rule says (LLP 0068.027.001)? `means` is that rule once more, written without naming.py, and what
the C gives says which declaration was meant. An attacker wrote the first form of it. Usage: names_random.py [FROM TO]"""
import os
import random
import re
import subprocess as sp
import sys
import tempfile
from concurrent.futures import ProcessPoolExecutor
from pathlib import Path

LASER = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(LASER))
LOW, UP, FILES = ["leave", "step", "max", "i_leave"], ["Row", "T", "i_Row"], ["main", "a", "b", "c", "d"]
FUNCTIONS = "fn", "any", "pub", "inline"                    # `three` is one as well, but no call here gives it as many as it takes
SAYS = {"fn": "fn {w}(p, q: u32) -> u32: return {n}", "inline": "inline fn {w}(p, q: u32) -> u32: return {n}", "pub": "pub fn {w}(p, q: u32) -> u32: return {n}",
        "any": "fn {w}(p, q: Z) -> u32: return {n}", "three": "fn {w}(p, q, r: u32) -> u32: return {n}", "const": "const {w} = {n}", "record": "record {w}: x: u32[{n}]", "sum": "sum {w}: A = {n}"}
# How a word is used. `P` begins the function whose number is looked at, and `k` is a number of its own.
CALLS = {"call": "P\treturn {w}(1, 2)", "dot": "P\tlet x: u32 = 1\n\treturn x.{w}(2)", "local": "P\tlet {w} = {w}(1, 2)\n\treturn {w}", "after": "P\tlet {w}: u32 = 1\n\treturn {w}({w}, 2)",
         "own": "fn h_{k}({w}: u32) -> u32: return {w}({w}, 2)\nP\treturn h_{k}({w}: 1)", "any": "fn g_{k}(x: Z) -> u32: return {w}(1, 2)\nP\treturn g_{k}(u32(1))",
         "loop": "P\tvar all = 0\n\tfor {w} in 0..<1: all +%= {w}(1, 2)\n\treturn all", "given": "P\treturn apply_{f}({w})"}
VALUES = {"value": "P\treturn {w}", "long": "P\tvar q: u32[{w}]\n\treturn q.len", "const": "const c_{k} = {w}\nP\treturn c_{k}",
          "case": "P\tfor i in 0..<200:\n\t\tmatch i:\n\t\t\t{w}: return i\n\t\t\t_: pass\n\treturn 0", "own_long": "fn h_{k}({w}: u32, q: u32[{w}]) -> u32: return q.len\nP\tvar q: u32[{w}]\n\treturn h_{k}(1, q)"}
SEVEN = {"plain": "P\tlet {w}: u32 = 7\n\treturn {w}", "taken": "fn h_{k}({w}: u32) -> u32: return {w}\nP\treturn h_{k}({w}: 7)",
         "filled": "fn s_{k}(p, q: u32) -> u32: return 7\nfn h_{k}({w}: fn(u32, u32) -> u32) -> u32: return {w}(1, 2)\nP\treturn h_{k}(s_{k})",
         "part": "record P_{k}: {w}: u32\nP\tlet r = P_{k}({w}: 7)\n\treturn r.{w}"}
TYPES = {"make": "P\treturn {w}().x.len", "type": "P\tvar r: {w}\n\treturn r.x.len", "in_record": "record P_{k}: y: {w}\nP\treturn P_{k}().y.x.len",
         "takes": "fn h_{k}(y: {w}) -> u32: return y.x.len\nP\tvar r: {w}\n\treturn h_{k}(r)", "own_type": "fn h_{k}({w}: {w}) -> u32: return {w}.x.len\nP\tvar r: {w}\n\treturn h_{k}(r)"}
CASES = {"sum": "P\treturn u32({w}.A)", "match": "P\tlet s = {w}.A\n\tmatch s:\n\t\tA: return u32(s)"}
FORMS = {**CALLS, **VALUES, **SEVEN, **TYPES, **CASES}


class File:
    def __init__(self):
        self.has, self.uses, self.open, self.probes = {}, [], set(), []


def program(r):
    """Files with what they declare, use and call open. A file is there once, and each that uses it may put something in front of its names, or use it under two names."""
    files, number, shown = {f: File() for f in FILES[:r.choice([3, 4, 5])]}, 10, set()
    for f, x in files.items():
        for w in LOW + UP:
            if r.random() < (.33 if w[:2] != "i_" else .1):
                number += 1
                kind = r.choice(["fn", "fn", "const", "any", "inline", "pub", "three"] if w in LOW else ["record", "record", "sum"])
                if kind == "pub" and (w in shown or w[:2] == "i_"):
                    kind = "fn"
                shown |= {w} if kind == "pub" else set()
                x.has[w] = kind, number
        for o in files:
            if o not in (f, "main") and r.random() < (.5 if f == "main" else .25):
                x.uses += [(o, s) for s in r.choices([[""], ["i_"], ["", "i_"], ["k_"]], [.7, .15, .1, .05])[0] if not s or not any(s == t for _, t in x.uses)]
    files["main"].uses = files["main"].uses or [("a", "")]
    todo = ["main"]
    for f in todo:                                          # which grows here
        todo += {o: 0 for o, _ in files[f].uses if o not in todo}
    files = {f: x for f, x in files.items() if f in todo}
    k = 0
    for f, x in files.items():
        if f != "main":
            x.open = {w for w in LOW[:3] + UP[:2] if r.random() < .15 and w not in x.has and not near(files, f, w)}
        for w in LOW + UP:
            if w == "max" and x.has.get(w, ("",))[0] == "pub":      # what C calls so may be declared where nothing else says the word
                continue
            for form in r.sample([*CALLS, *VALUES, *SEVEN], 5) if w in LOW else r.sample([*TYPES, *CASES], 4):
                k += 1
                x.probes.append((k, w, form))
    return files


def near(files, f, w):
    return [(o, v) for o, s in files[f].uses for v in files[o].has if s + v == w]


def clash(files, f, w):
    """Is this a declaration that could be mistaken for one of a file that is used here, or for the one of the language? Then it is refused."""
    kind = files[f].has[w][0]
    group = lambda k: "function" if k in FUNCTIONS else "type" if k in ("record", "sum") else k
    return any(group(files[o].has[v][0]) == group(kind) for o, v in near(files, f, w)) or w == "max" and kind in FUNCTIONS and kind != "pub"


def means(files, f, w):
    """The file and the word that this one stands for, "language", or None."""
    x, language = files[f], w == "max"
    if w in x.has:
        return f, w
    if there := near(files, f, w):
        return there[0] if len(there) == 1 and not language else None
    if w in x.open:
        if w in files["main"].has:
            return "main", w
        if there := near(files, "main", w):
            return there[0] if len(there) == 1 and not language else None
    if language:
        return None if any(v == w and kind == "pub" for o, y in files.items() for v, (kind, _) in y.has.items()) else "language"
    far = [(o, w) for o, y in files.items() if o != f and w in y.has]
    return far[0] if len(far) == 1 and not x.uses and w not in x.open and len(w) > 1 else None      # `T` stands for any type in a file that uses no other


def wanted(files, f, w, form):
    """What the function with this use of the word gives, None if it has to be refused, or "?" where the rule says nothing."""
    if form in SEVEN:
        return 7
    m = means(files, f, w)
    if m == "language":
        return 2 if form in ("call", "local", "after", "own", "any", "loop") else None
    kind, n = files[m[0]].has[m[1]] if m else ("", 0)
    if w == "T" and form == "takes" and kind not in ("record", "sum"):
        return "?"                                          # there it stands for any type
    return n if kind in (FUNCTIONS if form in CALLS else ("const",) if form in VALUES else ("record",) if form in TYPES else ("sum",)) else None


def write(folder, files, without=()):
    """The files, and which use of a word each line belongs to."""
    lines = {}
    for f, x in files.items():
        out = [f"use {o}" + (f" as {s[:-1]}" if s else "") for o, s in x.uses] + ([f"open {', '.join(sorted(x.open))}"] if x.open else [])
        out += [SAYS[kind].format(w=w, n=n) for w, (kind, n) in x.has.items()] + [f"fn apply_{f}(f: fn(u32, u32) -> u32) -> u32: return f(1, 2)"]
        for k, w, form in x.probes:
            if k not in without:
                for line in FORMS[form].format(w=w, k=k, f=f).replace("P\t", f"pub fn probe_{k}() -> u32:\n\t").split("\n"):
                    out.append(line)
                    lines[f + ".lsrr", len(out)] = k
        (folder / f"{f}.lsrr").write_text("\n".join(out) + "\n")
    return lines


def one(seed):
    """What is wrong with this program."""
    from program import Program
    files = program(random.Random(seed))
    clashes = 0
    while some := {(f, w) for f, x in files.items() for w in x.has if clash(files, f, w)}:      # all of them are refused, and then the program goes on without them
        with tempfile.TemporaryDirectory() as d:
            write(Path(d), files, {k for x in files.values() for k, _, _ in x.probes})
            g = Program(Path(d, "main.lsrr"))
            got = {(g.where(e.at).split(".")[0], next(w for w in files[g.where(e.at).split(".")[0]].has if re.search(rf"\b{w}\b", e.what))) for e in g.errors if "the same words could mean either" in e.what}
        if got != some:
            return [f"seed {seed}: these have to be refused, and only one way says so: {sorted(got ^ some)}"]
        clashes += len(some)
        for f, w in some:
            del files[f].has[w]
    uses = {k: (f, w, form, wanted(files, f, w, form)) for f, x in files.items() for k, w, form in x.probes}
    with tempfile.TemporaryDirectory() as d:
        d = Path(d)

        def refused(without=()):
            lines, out = write(d, files, without), {}
            g = Program(d / "main.lsrr")
            for x in g.fns("fn", "pub"):
                g.function(x)
            for e in g.errors:
                file, line = g.where(e.at).split(":")
                out.setdefault(lines.get((file, int(line)), f"{file}:{line}"), e.what)
            return out
        no = refused()
        bad = [f"seed {seed}: {k}: {what}" for k, what in no.items() if type(k) is str]
        bad += [f"seed {seed}: {f}.lsrr says {w} ({form}). That is {want}, and it was refused: {no[k]}" for k, (f, w, form, want) in uses.items() if k in no and type(want) is int]
        if bad:
            return bad
        if no := refused(no):
            return [f"seed {seed}: {k}: {what}" for k, what in no.items()]
        done = sp.run([sys.executable, "-B", LASER / "laser.py", "build", "main.lsrr", "-o", "o.c"], cwd=d, capture_output=True, text=True)
        if done.returncode:
            return [f"seed {seed}: {done.stderr[-300:]}"]
        there = [k for k in uses if f"probe_{k}(" in (d / "o.c").read_text()]
        (d / "m.c").write_text("#include <stdio.h>\n" + "".join(f"unsigned probe_{k}(void);\n" for k in there)
                               + f"int main(void) {{ {' '.join(f'printf({chr(34)}{k} %u{chr(92)}n{chr(34)}, probe_{k}());' for k in there)} }}\n")
        done = sp.run(["clang", "-w", "-O0", "-o", "m", "m.c", "o.c"], cwd=d, capture_output=True, text=True)
        if done.returncode:
            return [f"seed {seed}: {done.stderr[:300]}"]
        got = dict(map(int, line.split()) for line in sp.run([d / "m"], capture_output=True, text=True).stdout.splitlines())
    for k, n in got.items():
        f, w, form, want = uses[k]
        if want != "?" and n != want:
            bad.append(f"seed {seed}: {f}.lsrr says {w} ({form}), which gives {n}, and " + ("it has to be refused" if want is None else f"{want} is right"))
    return bad or len(got) + clashes


def main(first=0, end=60):
    with ProcessPoolExecutor(int(os.environ.get("JOBS", 4))) as pool:
        found = [*pool.map(one, range(first, end))]
    bad = [x for f in found if type(f) is list for x in f]
    print("\n".join([*bad[:40], f"{end - first} programs with {sum(f for f in found if type(f) is int):,} uses of a word that mean what the rule says, and {len(bad)} that don't"]))
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main(*map(int, sys.argv[1:3])))
