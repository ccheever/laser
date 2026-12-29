"""Who holds what: random programs that do anything with places of the stack, against an exact model of it. python3 -B tests/who_exact.py [SEED COUNT [show]]

They hold, ask where the stack ends, let go to there or 8 bytes above, write to places and read them, make objects, call each other, some of them inline, and leave blocks and loops in the middle. The model runs
each one 60 times with other chances. What the check says nothing about may never use an object that is gone, nor let go to a place above the end. This is the generator of a hunter: it found `y = f(y)` in a loop,
which more than 1,800 programs written by hand had missed. Every second program has more calls. See LLP 0068.028.000."""
import random
import sys
import tempfile
from pathlib import Path

import who_hunted
import who_random

OBJECTS, PLACES, RUNS = "xyz", "abc", 60
KINDS = {"hold": 20, "held": 13, "drop": 11, "put": 7, "read": 3, "run": 2, "made": 3, "use": 2, "if": 9, "loop": 7, "with": 6, "call": 12, "break": 7, "zero": 3, "copy": 3, "return": 3, "pop": 2}


class Out(Exception):
    """A way out of a block: "break", "continue", "return", or "stop" where the model has seen enough."""


def block(r, deep, fns, loop, inside, many=None):
    out, places = [], [*PLACES, "base", *["u", "w"] * inside]
    may = {**KINDS, **{k: KINDS[k] * (deep > 0) for k in ("if", "loop", "with")}, "call": (30 if r.calls else 12) * bool(fns), "break": 7 * loop, "return": 3 * (deep < 2)}
    for _ in range(many or (r.randint(3, 6) if deep >= 2 else r.randint(1, 3))):
        k, o, p, off = r.choices([*may], [*may.values()])[0], r.choice(OBJECTS), r.choice(places), r.choice([0, 0, 0, 8, 8, 16])
        one = r.choice([o, o, "0"])
        more = lambda: block(r, deep - 1, fns, loop or k == "loop", inside)
        if k == "call":
            f = r.choice(fns)
            out.append((k, f, r.choice(PLACES if f.gives_place else OBJECTS), p, r.choice(places), o, r.choice("pq")))
        else:
            out.append((k, *{"hold": lambda: (one,), "held": lambda: (r.choice(PLACES),), "drop": lambda: (p, 0 if r.random() < (.5 if r.calls else .85) else 8), "put": lambda: (p, off, one), "read": lambda: (o, p, off),
                             "made": lambda: (o,), "zero": lambda: (o,), "use": lambda: (o,), "copy": lambda: (r.choice(PLACES), p), "with": lambda: (one, more()), "loop": lambda: (r.choice([1, 3, 0, 0]), more()),
                             "if": lambda: (r.choice("pqrr"), more(), more() if r.random() < .4 else []), "break": lambda: (r.choice("pqr"), r.choice(["break", "break", "continue"]))}.get(k, tuple)()))
    return out


def lines(steps, tabs, count, gives):
    """The same as text. A condition `r` is a new chance each time, and so is a loop of 0 turns."""
    out, t = [], "\t" * tabs
    at, mark, when = lambda p, off: f"{p} + {off}" if off else p, lambda o: "0" if o == "0" else f"mark({o})", lambda c: "m.coin()" if c == "r" else c
    for k, *x in steps:
        if k == "if":
            out += [f"{t}if {when(x[0])}:", *lines(x[1], tabs + 1, count, gives), *([f"{t}else:", *lines(x[2], tabs + 1, count, gives)] if x[2] else [])]
        elif k == "loop":
            count.append(0)
            out += [f"{t}for i{len(count)} in 0..<{x[0] or 'm.chance() % 3'}:", *lines(x[1], tabs + 1, count, gives)]
        elif k == "with":
            out += [f"{t}with m.hold({mark(x[0])}):", *lines(x[1], tabs + 1, count, gives)]
        else:
            out.append(t + {"hold": lambda o: f"m.hold({mark(o)})", "held": lambda p: f"{p} = m.held()", "drop": lambda p, off: f"m.drop({at(p, off)})", "pop": lambda: "m.drop(m.held() - 8)",
                            "put": lambda p, off, o: f"m.put_at({at(p, off)}, {mark(o)})", "read": lambda o, p, off: f"{o} = of(m.place({at(p, off)}))", "run": lambda: "let _ = m.run(0)", "return": lambda: f"if m.coin(): return {gives}",
                            "made": lambda o: f"{o} = m.made()", "zero": lambda o: f"{o} = 0", "copy": lambda a, b: f"{a} = {b}", "use": lambda o: f"let _ = m.part({o}, 0)", "break": lambda c, how: f"if {when(c)}: {how}",
                            "call": lambda f, to, u, w, o, c: f"{to} = m.{f.name}({c}, {u}, {w}, {o})"}[k](*x))
    return out or [t + "pass"]


class Model:
    """The stack counted in words, and which objects are gone. `wrong`: one of those was used. `rose`: something was let go to a place above the end. `odd`: something was read or
    written up there, and nobody used it."""

    def __init__(self, r):
        self.r, self.stack, self.top, self.made, self.gone, self.wrong, self.rose, self.odd, self.fuel = r, {}, 5, 0, set(), False, False, False, 400

    def new(self):
        self.made += 1
        return self.made

    def look(self, o):
        self.wrong |= o in self.gone

    def at(self, i):
        self.odd |= i >= self.top
        return i

    def hold(self, o):
        self.look(o)
        self.stack[self.top] = o
        self.top += 1

    def drop(self, to):
        self.rose |= to > self.top
        self.top = to
        if to < 0:
            raise Out("stop")

    def go(self, steps, e):
        chance = lambda c: self.r.random() < .5 if c == "r" else e[c]
        for k, *x in steps:
            self.fuel -= 1
            if self.fuel < 0:
                raise Out("stop")
            if k == "hold":
                self.hold(e[x[0]])
            elif k == "held":
                e[x[0]] = self.top
            elif k in ("drop", "pop"):
                self.drop(e[x[0]] + x[1] // 8 if x else self.top - 1)
            elif k == "put":
                self.look(e[x[2]])
                self.stack[self.at(e[x[0]] + x[1] // 8)] = e[x[2]]
            elif k == "read":
                e[x[0]] = self.stack.get(self.at(e[x[1]] + x[2] // 8), 0)
            elif k == "run":
                self.gone |= set(range(1, self.made + 1)) - {self.stack.get(i) for i in range(self.top)}
                self.stack[self.top] = 0                    # whatever runs there writes above the end
            elif k == "return" and self.r.random() < .5 or k == "break" and chance(x[0]):
                raise Out(x[1] if x else k)
            elif k in ("made", "zero"):
                e[x[0]] = self.new() if k == "made" else 0
            elif k == "copy":
                e[x[0]] = e[x[1]]
            elif k == "use":
                self.look(e[x[0]])
            elif k == "if":
                self.go(x[1] if chance(x[0]) else x[2], e)
            elif k == "loop":
                for _ in range(x[0] or self.r.randrange(3)):
                    try:
                        self.go(x[1], e)
                    except Out as o:
                        if o.args[0] == "break":
                            break
                        if o.args[0] != "continue":
                            raise
            elif k == "with":
                was = self.top
                self.hold(e[x[0]])
                try:
                    self.go(x[1], e)
                except Out as o:
                    if o.args[0] != "stop":
                        self.drop(was)
                    raise
                self.drop(was)
            elif k == "call":
                e[x[1]] = self.call(x[0], e[x[2]], e[x[3]], e[x[4]], e[x[5]])

    def call(self, f, u, w, o, c):
        other = o if f.inline else self.new()
        e = {"p": c, "q": c, "u": u, "w": w, "x": o, "y": other, "z": other, "0": 0, **dict.fromkeys([*PLACES, "base"], self.top)}
        try:
            self.go(f.steps, e)
        except Out as out:
            if out.args[0] == "stop":
                raise
        got = self.top if f.gives == "m.held()" else e[f.gives]
        if not f.gives_place and not f.inline:              # what an inline function gives is looked at where somebody uses it
            self.look(got)
        return got


class Fn:
    def __init__(self, r, name, fns):
        self.name, first = name, [("drop", r.choice("uw"), 0)] * (r.random() < .3)
        self.steps = first + block(r, 1, fns, False, True, r.randint(1, 4))
        self.gives_place, self.inline = r.random() < .5, r.random() < .25
        self.gives = r.choice(["m.held()", "a", "u", "w"] if self.gives_place else "xy")

    def text(self):
        own = [*(f"\tvar {n} = {'x0' if n == 'x' or self.inline else 'm.made()' if n == 'y' else 'y'}" for n in OBJECTS), "\tlet base = m.held()", *(f"\tvar {n} = base" for n in PLACES)]
        return "\n".join([f"{'inline ' * self.inline}fn {self.name}(edit m: Cage, p: bool, u, w: u64, x0: u32) -> {'u64' if self.gives_place else 'u32'}:", "\tlet q = p", *own, *lines(self.steps, 1, [], self.gives), f"\treturn {self.gives}\n"])


def program(r, calls=False):
    """`calls`: more calls, and more counting from a place, as one of two in a row can hide what the other one left."""
    r.calls, fns = calls, []
    for name in ["f", "g"][:r.choice([1, 1, 2])]:
        fns.append(Fn(r, name, list(fns)))
    steps, used = block(r, 2, fns, False, False), r.choice(OBJECTS)
    steps.insert(r.randint(0, len(steps)), ("hold", used))
    steps += [("run",), ("use", used), ("drop", "base", 0)]
    own = [*(f"\tvar {n} = m.made()" for n in OBJECTS), "\tlet base = m.held()", *(f"\tvar {n} = base" for n in PLACES)]
    text = "".join(f.text() for f in fns) + "\n".join(["pub fn go(edit m: Cage, p, q: bool) -> u32:", *own, *lines(steps, 1, [], "0"), "\treturn 0\n"])
    wrong = rose = odd = False
    for i in range(RUNS):
        m = Model(random.Random(i))
        e = {"p": i % 2 == 0, "q": i // 2 % 2 == 0, "0": 0, **{n: m.new() for n in OBJECTS}, **dict.fromkeys([*PLACES, "base"], m.top)}
        try:
            m.go(steps, e)
        except Out:
            pass
        wrong, rose, odd = wrong or m.wrong, rose or m.rose, odd or m.odd
    return text, wrong, rose, odd


def main(seed=1, count=1000, show=""):
    past = fine = refused = bad = 0
    with tempfile.TemporaryDirectory() as d:
        path = Path(d, "main.lsrr")
        for i in range(int(count)):
            text, wrong, rose, odd = program(random.Random(f"{seed}-{i}"), i % 2)
            path.write_text(who_random.CAGE + text)
            told, broken = who_hunted.told(path)
            if told is None:
                print(f"{seed}-{i} doesn't build: {broken}\n{text}")
                return 1
            if show:
                print(text, *told, f"wrong {wrong}, rose {rose}\n", sep="\n")
            if (wrong or rose) and not told:
                past += 1
                print(f"{seed}-{i} {'uses an object that is gone' if wrong else 'lets go to a place above the end'}, and nothing is said:\n{text}")
            bad += wrong or rose
            if not (wrong or rose or odd):
                fine, refused = fine + (not told), refused + bool(told)
    print(f"{past} of {bad} random programs that go wrong get past. Of those that are right {fine} are fine and {refused} are refused")
    return past or not fine or not bad


if __name__ == "__main__":
    sys.setrecursionlimit(10000)
    sys.exit(bool(main(*sys.argv[1:])))
