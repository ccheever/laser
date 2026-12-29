"""Who holds what: random programs that ask where the stack stands, let go to there and call each other with it, against a model of what really happens. python3 -B tests/who_places.py [SEED COUNT]

What the check lets through may not use an object that is gone, nor let go to a place above the end. It looks at some that got past it once, and at COUNT others. With a SEED that ends with `i` most of these functions are inline, there are blocks
that hold something, and all of it goes the way on which most got past: hold something or not, ask for the place, let go of more than that, hold what is needed, and let go to that place."""
import itertools
import random
import sys
import tempfile
from pathlib import Path

import who_hunted

CAGE = (Path(__file__).parent / "who_holds.txt").read_text().split("\n\n", 1)[1].split("--------\n")[0]
OBJECTS, PLACES, FOUND = "xyz", "abc", [("1", 2947), ("2", 820), ("3", 722)]


def block(r, deep, fns, inside=False):
    out, places = [], [*PLACES, "base", "base", *["was"] * 2 * inside]
    for _ in range(r.randint(5, 11) if deep == 2 else r.randint(1, 4)):
        k = r.random()
        if k < .36:
            out.append(("hold", r.choice(OBJECTS)))
        elif k < .5:
            out.append(("held", r.choice(PLACES)))
        elif k < .52:
            out.append(("copy", *r.sample(PLACES, 2)))
        elif k < .72:
            out.append(("drop", r.choice(places)))
        elif k < .73:
            out.append(("made", r.choice(OBJECTS)))
        elif k < .79:
            out.append(("pick", r.choice(PLACES), r.choice("pq"), r.choice(PLACES), r.choice(PLACES)))
        elif k < .83 and deep and r.more:
            out.append(("with", r.choice(OBJECTS), block(r, deep - 1, fns, inside)))
        elif k < .92 and deep:
            out.append(("if", r.choice("pq"), block(r, deep - 1, fns, inside), block(r, deep - 1, fns, inside) if r.random() < .4 else []))
        elif k < .96 and deep:
            out.append(("loop", r.randint(1, 3), block(r, deep - 1, fns, inside)))
        elif fns:
            out.append(("call", r.choice(PLACES), r.choice(fns), r.choice(PLACES)))
    return out


def aimed(r, fns, used):
    few = lambda often: block(r, 1, fns)[:1] if r.random() < often else []
    hold, a, b = ("hold", used), *r.sample(PLACES, 2)
    low = r.choice(["base", "base", a])
    unsure = r.choice([[("if", "p", [hold], [])], [("loop", r.randint(1, 3), [("if", "p", [hold], [])])], [("if", "p", [hold], [("held", a)])], [hold], [hold, ("held", a), hold]])
    down = r.choice([[("drop", low)], [("with", used, [("drop", low)])], [("if", "q", [("drop", low)], few(.3))], *[[("call", r.choice(PLACES), f, low)] for f in fns * 2]])
    return [*few(.2), *unsure, *few(.15), ("held", b), *few(.3), *down, *few(.2), hold, *few(.3), r.choice([("drop", b), ("with", used, [("drop", b)])]), *few(.2)]


def lines(steps, tabs, count):
    out, t = [], "\t" * tabs
    body = lambda b: lines(b, tabs + 1, count) or [t + "\tn +%= 1"]
    for what, *x in steps:
        if what == "if":
            out += [f"{t}if {x[0]}:", *body(x[1]), *([f"{t}else:", *body(x[2])] if x[2] else [])]
        elif what == "with":
            out += [f"{t}with m.hold(mark({x[0]})):", *body(x[1])]
        elif what == "loop":
            count.append(0)
            out += [f"{t}for i{len(count)} in 0..<{x[0]}:", *body(x[1])]
        elif what == "pick":
            out += [f"{t}if {x[1]}: {x[0]} = {x[2]}", f"{t}else: {x[0]} = {x[3]}"]
        else:
            out.append(t + {"hold": "m.hold(mark({0}))", "held": "{0} = m.held()", "copy": "{0} = {1}", "drop": "m.drop({0})", "made": "{0} = m.made()", "call": "{0} = m.{1}(p, q, {2}, x)"}[what].format(*x))
    return out


class Model:
    """The stack as it is in memory: what was let go still lies there, and counts again if the end moves over it."""

    def __init__(self, fns):
        self.fns, self.memory, self.top, self.count, self.gone, self.rose = fns, {}, 5, 0, set(), False

    def made(self):
        self.count += 1
        return self.count

    def collect(self):
        self.gone |= set(range(1, self.count + 1)) - {self.memory.get(i) for i in range(self.top)}

    def go(self, steps, env):
        for what, *x in steps:
            if what == "hold":
                self.memory[self.top] = env[x[0]]
                self.top += 1
            elif what == "held":
                env[x[0]] = self.top
            elif what == "copy":
                env[x[0]] = env[x[1]]
            elif what == "drop":
                self.rose |= env[x[0]] > self.top
                self.top = env[x[0]]
            elif what == "made":
                env[x[0]] = self.made()
            elif what == "pick":
                env[x[0]] = env[x[2] if env[x[1]] else x[3]]
            elif what == "if":
                self.go(x[1] if env[x[0]] else x[2], env)
            elif what == "with":
                was = self.top
                self.go([("hold", x[0]), *x[1]], env)
                self.rose |= was > self.top
                self.top = was
            elif what == "loop":
                for _ in range(x[0]):
                    self.go(x[1], env)
            else:
                env[x[0]] = self.call(x[1], env, env[x[2]])

    def call(self, name, env, was):
        steps, gives = self.fns[name]
        y = self.made()
        env = {"p": env["p"], "q": env["q"], "was": was, "x": env["x"], "y": y, "z": y, **dict.fromkeys(["base", *PLACES], self.top)}
        self.go(steps, env)
        return self.top if gives == "m.held()" else env[gives]


def written(name, steps, gives, inline=False):
    begins = ["let base = m.held()", *(f"var {n} = base" for n in PLACES), "var plain n: u32 = 0"]
    if name:
        head = ["inline " * inline + f"fn {name}(edit m: Cage, p, q: bool, was: u64, x0: u32) -> u64:", "\tvar x = x0", "\tvar y = m.made()", "\tvar z = y"]
        ends = [f"if n > 100: return {gives}", f"return {gives}"]
    else:
        head = ["pub fn all(edit m: Cage, p, q: bool) -> u32:", *(f"\tvar {n} = m.made()" for n in OBJECTS)]
        ends = ["let _ = m.run(0)", f"let v = m.part({gives}, 0)", "m.drop(base)", "return v +% n"]
    return "\n".join([*head, *("\t" + x for x in begins), *lines(steps, 1, []), *("\t" + x for x in ends)]) + "\n"


def look(seed, i):
    """Does it use what is gone, does it let go upwards, and what is told of it?"""
    r, fns = random.Random(f"{seed}-{i}"), {}
    r.more = seed[-1:] == "i"
    for f in ["f", "g"][:r.randint(0, 2)]:
        fns[f] = [("drop", "was")] * (r.more and r.random() < .5) + block(r, 1, list(fns), True), r.choice(["m.held()", "a", "was", "b"])
    steps, used = block(r, 2, list(fns)) if not r.more else None, r.choice(OBJECTS)
    steps = steps or aimed(r, list(fns), used)
    text = CAGE + "".join(written(f, *x, r.more and r.random() < .7) for f, x in fns.items()) + written("", steps, used)
    bad = rose = False
    for p, q in itertools.product((False, True), repeat=2):
        m = Model(fns)
        env = {"p": p, "q": q, **{n: m.made() for n in OBJECTS}, **dict.fromkeys(["base", *PLACES], m.top)}
        m.go(steps, env)
        m.collect()
        bad, rose = bad or env[used] in m.gone, rose or m.rose
    with tempfile.TemporaryDirectory() as d:
        (Path(d) / "main.lsrr").write_text(text)
        told, wrong = who_hunted.told(Path(d) / "main.lsrr")
    assert told is not None, f"{wrong}\n{text}"
    return bad, rose, told, text


def main(seed=None, count=800):
    n, bad = {"right and fine": 0, "wrong and refused": 0, "right, and refused": 0}, []
    for s, i in [*FOUND, *((x, i) for x in ([seed] if seed else ["1", "1i"]) for i in range(int(count)))]:
        wrong, rose, told, text = look(s, i)
        if wrong and not told:
            bad.append(f"seed {s}, program {i}: this uses an object that is gone, and nothing is told of it\n{text[len(CAGE):]}")
        elif rose and not told:
            bad.append(f"seed {s}, program {i}: this lets go to a place above the end, and nothing is told of it\n{text[len(CAGE):]}")
        elif not rose:
            n["wrong and refused" if wrong else "right, and refused" if told else "right and fine"] += 1
    print("\n".join(bad) or f"no random program with places of the stack gets past: {', '.join(f'{c} {what}' for what, c in n.items())}")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(main(*sys.argv[1:]))
