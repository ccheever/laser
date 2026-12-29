"""Who holds what: all small programs about places of the stack, against an exact model. python3 -B tests/who_small.py [STEPS [COUNT [SEED]]]

One object, which is held all along or not, two places, and one function that is given a place, lets go to it or not, holds something or not, and gives a place back. It gets into its caller in nine ways: called, inline, handed over, through another one, with a place that is lent or in a record, or it may fail. Each order of so many steps is tried, or COUNT of them, picked by
chance, and the model goes through every way that a `coin` can fall. What the check says nothing about may never use the object when it is gone, nor let go to a place above the end. Two calls in a row that
hid what the first one left were five lines, and 100,000 longer programs made by chance had not hit them. See LLP 0068.028.000."""
import itertools
import random
import re
import sys
import tempfile
from pathlib import Path

import who_hunted
import who_random

import held

held.MOST = 1 << 30                                         # each function counts by itself

# What the function does: before, in the middle, and what it gives.
FIRST = {"": "", "drop": "\tm.drop(u)\n"}
THEN = {"": "", "hold": "\tm.hold(0)\n", "two": "\tm.hold(0)\n\tm.hold(0)\n", "coin": "\tif m.coin(): m.hold(0)\n", "put": "\tm.put_at(u, 0)\n", "copy": "\tm.hold(m.place(u))\n"}
GIVES = {"u": "u", "held": "m.held()", "next": "u + 8"}
CALLEES = list(itertools.product(FIRST, THEN, GIVES))
STEPS = {"H": "m.hold(mark(x))", "N": "m.hold(0)", "C": "if m.coin(): m.hold(0)", "A": "a = m.held()", "B": "b = m.held()", "=": "b = a", "d": "m.drop(a)", "D": "m.drop(a + 8)", "e": "m.drop(b)", "E": "m.drop(b + 8)",
         "f": "a = m.F(a)", "g": "b = m.F(a)", "h": "a = m.F(b)", "i": "let _ = m.F(a)", "j": "a = m.F(m.held())", "k": "let _ = m.F(m.held())", "l": "let _ = m.F(b)", "p": "m.put_at(a, mark(x))", "P": "m.put_at(a + 8, mark(x))", "0": "m.put_at(a, 0)",
         "R": "let _ = m.run(0)", "?": "if m.coin(): a = b", "x": "x = of(m.place(a))"}
HEAD = "f{i}(edit m: Cage, u: u64) -> u64"
HOW = {                                                     # how the function gets into its caller, what stands beside it, and how it is called: T is what is set, or nothing, and U is what it is given
    "": ("fn " + HEAD, "", "T = m.f{i}(U)"),
    "inline": ("inline fn " + HEAD, "", "T = m.f{i}(U)"),
    "handed": ("fn " + HEAD, "inline fn via{i}(edit m: Cage, at: u64, how: fn(edit Cage, u64) -> u64) -> u64: return how(edit m, at)\n", "T = via{i}(edit m, U, f{i})"),
    "deep": ("fn " + HEAD, "fn via{i}(edit m: Cage, at: u64) -> u64: return m.f{i}(at)\n", "T = m.via{i}(U)"),
    "in line, deep": ("fn " + HEAD, "inline fn via{i}(edit m: Cage, at: u64) -> u64:\n\tlet got = m.f{i}(at)\n\treturn got\n", "T = m.via{i}(U)"),
    "edit": ("fn " + HEAD, "fn via{i}(edit m: Cage, edit at: u64): at = m.f{i}(at)\n", "var t{k} = U|m.via{i}(edit t{k})|T = t{k}"),
    "edit, in line": ("fn " + HEAD, "inline fn via{i}(edit m: Cage, edit at: u64): at = m.f{i}(at)\n", "var t{k} = U|m.via{i}(edit t{k})|T = t{k}"),
    "fails": ("fn " + HEAD, "fn via{i}(edit m: Cage, at: u64) -> u64 or Bad:\n\tlet got = m.f{i}(at)\n\tif m.coin(): return Bad.Bad\n\treturn got\n", "let t{k} = U|T = m.via{i}(t{k}) else: t{k}"),
    "record": ("fn " + HEAD, "record Duo{i}: a, b: u64\nfn via{i}(edit m: Cage, d: Duo{i}) -> Duo{i}: return Duo{i}(a: d.b, b: m.f{i}(d.a))\n", "let t{k} = m.via{i}(Duo{i}(a: U, b: 0))|T = t{k}.b"),
}
MANY = 80                                                   # functions in one file


class More(Exception):
    """One more coin is needed."""


class Model:
    def __init__(self, callee, coins, how):
        self.callee, self.coins, self.at, self.stack, self.top, self.gone, self.wrong, self.odd, self.how, self.x = callee, coins, 0, {}, 5, False, False, False, how, True

    def coin(self):
        if self.at == len(self.coins):
            raise More
        self.at += 1
        return self.coins[self.at - 1]

    def hold(self, what):
        self.wrong |= what and self.gone
        self.stack[self.top] = what
        self.top += 1

    def drop(self, to):
        self.wrong |= to > self.top
        self.top = to

    def put(self, to, what):
        self.odd |= to >= self.top
        self.wrong |= what and self.gone
        self.stack[to] = what

    def call(self, u):
        first, then, gives = self.callee
        if first:
            self.drop(u)
        if then in ("hold", "two") or then == "coin" and self.coin():
            self.hold(False)
        if then == "two":
            self.hold(False)
        if then == "put":
            self.put(u, False)
        if then == "copy":
            self.odd |= u >= self.top
            self.hold(self.stack[u])
        got = {"u": u, "held": self.top, "next": u + 1}[gives]
        return u if self.how == "fails" and self.coin() else got

    def run(self):
        self.gone |= not any(self.stack[i] for i in range(5, self.top))
        self.stack[self.top] = False

    def go(self, steps, loop, kept):
        if kept:
            self.hold(True)
        a = b = base = self.top
        turns = 0
        while True:
            for s in steps[loop if turns else 0:]:
                if s in "HNC":
                    if s != "C" or self.coin():
                        self.hold(s == "H" and self.x)
                elif s in "AB":
                    a, b = (self.top, b) if s == "A" else (a, self.top)
                elif s == "=":
                    b = a
                elif s in "dDeE":
                    self.drop((a if s in "dD" else b) + (s in "DE"))
                elif s in "fghijkl":
                    got = self.call(a if s in "fgi" else b if s in "hl" else self.top)
                    a, b = got if s in "fhj" else a, got if s == "g" else b
                elif s in "pP0":
                    self.put(a + (s == "P"), s != "0" and self.x)
                elif s == "R":
                    self.run()
                elif s == "x":
                    self.odd |= a >= self.top
                    self.x = self.stack[a]
                elif self.coin():
                    a = b
                if self.wrong:
                    return
            turns += 1
            if loop is None or turns == 3 or not self.coin():
                break
        self.run()
        self.wrong |= self.gone and self.x
        self.drop(base)


def judged(callee, steps, loop, kept=False, how=""):
    """Does any way through it go wrong? And does any do something above the end that nobody uses?"""
    todo, wrong, odd = [()], False, False
    while todo and not wrong:
        coins = todo.pop()
        m = Model(callee, coins, how)
        try:
            m.go(steps, loop, kept)
        except More:
            todo += [(*coins, False), (*coins, True)]
            continue
        except KeyError:                                    # a place that was never written
            m.odd = True
        wrong, odd = wrong or m.wrong, odd or m.odd
    return wrong, odd


def text(i, callee, steps, loop, kept=False, how=""):
    first, then, gives = callee
    head, more, called = (x.replace("{i}", str(i)) for x in HOW[how])

    def lines(k, s):
        """The lines that such a step is."""
        m = re.match(r"(.*) = m\.F\((.*)\)$", STEPS[s])
        return [STEPS[s]] if not m else [x.replace("T", m[1], 1).replace("U", m[2]).replace("{k}", str(k)) for x in called.split("|")]
    at = len(steps) if loop is None else loop               # from there on it is in a loop
    out = [f"{head}:\n{FIRST[first]}{THEN[then]}\treturn {GIVES[gives]}\n{more}", f"fn go{i}(edit m: Cage):\n\tvar x = m.made()\n{chr(9) + STEPS[chr(72)] + chr(10) if kept else str()}\tlet base = m.held()\n\tvar a = base\n\tvar b = base\n"]
    for j, s in enumerate(steps):
        out += ["\tfor i in 0..<3:\n"] * (j == at) + [f"{chr(9) * (1 + (j >= at))}{x}\n" for x in lines(j, s)]
    if loop is not None:
        out.append("\t\tif m.coin(): break\n")
    return "".join(out) + "\tlet _ = m.run(0)\n\tlet _ = m.part(x, 0)\n\tm.drop(base)\n"


def main(steps=3, count=0, seed=1):
    r, some, past, bad, right, refused = random.Random(int(seed)), [], 0, 0, 0, 0

    def look():
        nonlocal past, refused, some
        out, at = who_random.CAGE, []
        for i, (*x, _) in enumerate(some):
            at.append(out.count("\n") + 1)
            out += text(i, *x)
        path.write_text(out + "pub fn go(edit m: Cage, plain what: u32) -> u32:\n\tmatch what:\n" + "".join(f"\t\t{i}: m.go{i}()\n" for i in range(len(some))) + "\t\t_: return 0\n\treturn 0\n")
        told, broken = who_hunted.told(path)
        if told is None:
            sys.exit(f"this doesn't build: {broken}")
        lines = [int(n) for x in told for n in re.findall(r"main\.lsrr:(\d+)", x)[:1]]
        for (callee, s, loop, kept, how, wrong), a, b in zip(some, at, [*at[1:], out.count("\n") + 1]):
            said = any(a <= n < b for n in lines)
            refused += said and not wrong
            if wrong and not said:
                past += 1
                print(f"nothing is said, {how} {' '.join(callee)} {''.join(s)}{', held all along' * kept}{f' in a loop from {loop}' if loop is not None else ''}:\n{text('', callee, s, loop, kept, how)}")
        some = []
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "main.lsrr")
        steps, loops = int(steps), (None, *range(int(steps)))
        calls = lambda s: CALLEES if {*"fghijkl"} & {*s} else CALLEES[:1]
        pick = lambda: (s := r.choices([*STEPS], k=steps)) and (r.choice(calls(s)), s, r.choice(loops), r.random() < .5, r.choice([*HOW]))
        for callee, s, loop, kept, how in (pick() for _ in range(int(count))) if int(count) else ((c, s, *x) for s in itertools.product(STEPS, repeat=steps) for c, *x in itertools.product(calls(s), loops, (False, True), HOW if calls(s)[1:] else ("",))):
            if kept or {"H", "p", "P"} & {*s}:              # otherwise nobody ever holds it
                wrong, odd = judged(callee, s, loop, kept, how)
                if wrong or not odd:
                    bad, right = bad + wrong, right + (not wrong)
                    some.append((callee, s, loop, kept, how, wrong))
                if len(some) == MANY:
                    look()
        if some:
            look()
    print(f"{past} of {bad} small programs that go wrong get past. Of {right} that are right {refused} are refused")
    return past or not bad or not right


if __name__ == "__main__":
    sys.setrecursionlimit(10000)
    sys.exit(bool(main(*sys.argv[1:])))
