"""Laws for `stops`. A law is a function that nobody calls: it is given anything at all, calls what it is about, and asserts. So what it calls is known by its `gives`, as
always, and an assert that can be shown is so for lists of every length. LLP 0068.009.

That says something only if an assert is ever reached. A law that goes home early for every input says nothing, and a prover is content with it. So a law is called
proved only if a run got to each of its asserts, and to an element if it speaks of each."""
from names import leaves
from stops import Marked, Proof


class Lawful:
    """A part of the body of a law: a failure that it tries breaks it."""

    def e_try(self, e, want):
        from names import TRY
        from program import say
        t, c = self.expr(e[2])
        if not (isinstance(t, tuple) and t[0] == "or"):
            self.fail(e[1], f"{say(t)} cannot fail, so there is nothing to try")
        x = c if c in self.held else self.hold(t, c)
        self.put(f"if ({x}.why) {self.stop(TRY, e[1])};")
        if x in self.held and t[1]:
            return t[1], self.part_of(t, x)
        return t[1], f"{x}.x" if t[1] else ""


class MarkedLaw(Lawful, Marked):
    pass


class Law(Lawful, Proof):
    pass


def as_functions(g, names):
    """From here on these laws are functions of this model."""
    for p, body in ((g, Law), (g.plain, MarkedLaw)):
        p.laws = {n: body for n in names}
        for n in names:
            _, at, _, params, *_, code = p.decls[n][:6]
            p.decls[n] = "fn", at, n, [("edit" if t == "Luck" else mode, x, t) for mode, x, t in params], None, code


class Marks:
    """Which asserts of the laws a run gets to. Each gets a block of its own, and a run says which blocks it has been in."""

    def __init__(self, g, names):
        self.nowhere = {}                                   # and where it says that nothing gets to, if it says nothing else
        self.g, self.mine = g, {}                           # for each law, its marks: what stands in the block, where, and what it means that nobody gets there
        for d in g.fns("law"):
            if not names or d[2] in names:
                self.mine[d[2]] = []
                self.put(d[2], d[5])
                if not leaves(d[5]):
                    self.mark(d[2], d[5], len(d[5]), d[1], "its end", asserts=False)

    def mark(self, law, block, i, at, what, more=(), cond=None, asserts=True):
        inside = list(more)
        block.insert(i, ("if", at, cond or ("bool", at, True), inside, []))
        self.mine[law].append((inside, at, what, asserts))

    def put(self, law, x):
        if isinstance(x, tuple):
            for y in x:
                self.put(law, y)
        if not isinstance(x, list):
            return
        for y in x:
            self.put(law, y)
        i = 0
        while i < len(x):
            s = x[i]
            if isinstance(s, tuple) and s[:1] == ("assert",) and leaves([s]):
                self.nowhere.setdefault(law, s[1])
            elif isinstance(s, tuple) and s[:1] == ("assert",):       # `assert false` says that nobody gets there
                e = s[2]
                if e[0] == "every" and not calls(e[5]):     # and there has to be an element
                    self.mark(law, x, i, s[1], "an element", cond=("bin", s[1], ">", ("dot", s[1], e[5], "len"), ("num", s[1], 0)))
                    i += 1
                self.mark(law, x, i, s[1], "", [s])
                del x[i + 1]
            i += 1

    def never(self, law, reached):
        """The first of its asserts that no run got to, or nothing."""
        mine = self.mine.get(law, [])
        asserts = [m for m in mine if m[3]]
        for block, at, what, _ in asserts or mine:          # one that asserts nothing itself has to get to its end
            if self.g.blocks.get(id(block)) not in reached:
                return at, what


def calls(e):
    return isinstance(e, (tuple, list)) and (e[:1] == ("call",) or any(calls(x) for x in e))
