"""count(xs, v): how many elements of xs are v. And same_items(xs, ys), which only facts and laws ask: is each value in both as often?

In a proof an array also has, for a few values, how many of them stand before each chosen place (points.py). One of these values is any at all, and what is so for
that one is so for all of them. A change of one element changes these numbers by what it takes away and what it brings. LLP 0068.005."""
import re

from names import FACTS, Name, nodes
from program import listed, loan, say, word

COUNT = """static u32 {n}(const {c} *p, u64 n, {t} v) {{ p = HIDDEN_(p), v = SPREAD_({t}, v); u32 r = 0; for (u64 i = 0; i < n; i++) {{ if (!SUMS) JUMP; r += p[i] == v; }} return r; }}"""
ITEMS = """static u64 {n}(const {c} *p, u64 n) {{ u64 r = 0; for (u64 i = 0; i < n; i++) {{ JUMP; u64 x = (u64)p[i] + salt_; x = (x ^ x >> 30) * 0xbf58476d1ce4e5b9;
    x = (x ^ x >> 27) * 0x94d049bb133111eb; r += x ^ x >> 31; }} return r; }}"""


def straight(e):
    """Where `same_items` may speak of one value and mean all of them: it is a fact, or stands between `and`s. In `this or that` the one may be wrong for some values
    and the other for others, and `not` turns the question around, so there it is only known to be false if it is."""
    asked = lambda x: x[0] == "call" and x[2][0] == "name" and x[2][2] == "same_items"
    if asked(e):
        yield id(e[3])
    elif e[0] == "bin" and (e[2] == "&&" or e[2] == "||" and not all(any(map(asked, nodes(x))) for x in e[3:5])):
        yield from straight(e[3])
        yield from straight(e[4])


def straight_of(g):
    for n, d in list(g.parsed()):
        if n not in g.straight:
            g.straight[n] = {i for s in nodes(d[5]) if s[0] in FACTS or s[0] == "assert" for i in straight(s[2])} if d[0] in ("fn", "pub") else ()
    return {i for x in g.straight.values() for i in x}


class Counts:
    """A part of Body."""

    def items(self, e, at, who):
        """The list that is asked about, and what it is a list of."""
        if e[0] == "call":
            t, c = self.expr(e)
            p = self.as_list(Name(t, c, "read"))
        else:
            p = self.place(e)
        if not (isinstance(p.t, tuple) and p.t[0] in ("array", "loan", "list")):
            self.fail(at, f"{who} goes through a list, and this is {say(p.t)}")
        t = p.t[1]
        if not (word(t) or t == "bool" or isinstance(t, tuple) and self.g.flat(t)):
            self.fail(at, f"{who} is for lists of whole numbers, bytes and plain names, not of {say(t)}")
        return p, t

    def as_list(self, p):
        return p

    def counting(self, name, args, at):
        if name == "same_items" and not self.sure and self.d[2] not in getattr(self.g, "laws", ()):      # `check` asks about a law as if it were a function
            self.fail(at, "same_items(…) is for facts and laws. It looks at sums over both lists, and a program that goes on by that could be fooled")
        p, t = self.items(args[0], at, name)
        self.straight = id(args) in straight_of(self.g)
        mark, used, lines = self.marked(), p.places(), len(self.out)
        if name == "count":
            v = self.value(args[1], t)
            self.in_use(used, mark)
            v = v if self.settled(v) else self.hold(t, v)
            self.from_before(p, lines)                      # so the list is looked up first, and what it has is counted last
            return "u32", self.tally(p, t, v, at)
        q, t2 = self.items(args[1], at, name)
        self.in_use(used, mark)
        self.from_before(p, lines)
        if t != t2:
            self.fail(at, f"one is a list of {say(t)}, and the other of {say(t2)}")
        return "bool", self.as_often(p, q, t, at)

    def through(self, what, form, t):
        c = self.g.c(t)
        self.g.helpers.setdefault(f"{what}_{c}", form.format(n=f"{what}_{c}", c=self.g.at(t), t=c))
        return f"{what}_{c}"

    def walked(self, p, at):
        """Where these elements are for a function that goes through all of them, and how many."""
        base, n = self.elements(p, at)
        return self.elements_at(p.t, p.c) if p.t[0] == "array" else base, n

    def tally(self, p, t, v, at):
        base, n = self.walked(p, at)
        return f"{self.through('count', COUNT, t)}({base}, {n}, {v})"

    def as_often(self, p, q, t, at):
        (a, n), (b, m), f = self.walked(p, at), self.walked(q, at), self.through("items", ITEMS, t)
        return f"({n} == {m} && {f}({a}, {n}) == {f}({b}, {m}))"


class CountsShown:
    """The same for a proof: a part of Proof."""

    def as_list(self, p):
        return self.whole_place(p)

    def both_ends(self, p, t, at):
        """What it holds, where it begins and ends there, and how long it is."""
        (_, n), (v, off) = self.elements(p, at), self.content(p)
        first, last = (self.same_end(x) for x in (off, f"{off} + {n}"))
        return v, self.see_once(t, first), self.see_once(t, last), n

    def same_end(self, i):
        """`old(xs)` has never been anywhere else, or longer, than xs."""
        return re.sub(r"\b(\w+)\.(off|len)\b", lambda m: f"{self.first_of.get(m[1], m[1])}.{m[2]}", i)

    def see_once(self, t, i):
        """A place that never moves is one place, however often somebody asks."""
        if self.silent or not all(x[0].isdigit() or x in self.fixed and x not in self.held or x in self.lent_lists for x in re.findall(r"(?<![.\w])\w+", i)):
            return self.see(t, i, "c")
        key = self.g.content(t), i
        if key not in self.seen_once:
            self.seen_once[key] = self.see(t, i, "c")
        else:                                               # the first look may stand in a branch that this run didn't take, or in an earlier call
            self.put(f"AGAIN({self.seen_once[key].spot}, {i});")
        return self.seen_once[key]

    def upto(self, t, v, i, j, what="0"):
        """How many are there before this place. If it is zeros that are counted, how many are missing: so take the difference of two places and add ZEROS."""
        f = self.g.on("fore", t)
        return f"{f}({v}, {j}, {what}, {i})" if getattr(i, "spot", None) is None else f"FORE({i.spot}, {f}, {v}, {j}, {what}, {i})"

    def in_lanes(self, p, t, x, n):
        """As often as a value is in the first n of these lanes, it is in the piece that they came from."""
        if self.counts and not self.silent and not (p.t[0] == "array" and not self.g.vague(p.t)):
            v, off = self.content(p)
            lo, hi, c = self.see(t[1], off, "c"), self.see(t[1], f"{off} + {n}", "c"), self.g.content(t[1])
            there = " + ".join(f"({k} < {n} && {x}[{k}] == VAL_{c}[j])" for k in range(t[2]))
            self.put(f"LANES({c}, {self.upto(t[1], v, hi, 'j')} - {self.upto(t[1], v, lo, 'j')} + ZEROS({c}, j, (u32)({n})) == {there})")

    def tally(self, p, t, v, at):
        if p.t[0] == "array" and not self.g.vague(p.t):
            return super().tally(p, t, v, at)
        near, lo, hi, n = self.both_ends(p, t, at)
        c = self.g.content(t)
        j = f"V{self.g.values.setdefault((self.g.content(t), v), len(self.g.values))}_{self.g.content(t)}"
        x = self.fresh()
        self.put(f"u32 {x} = {self.g.on('what', t)}({j}, {v}) ? {self.upto(t, near, hi, j, v)} - {self.upto(t, near, lo, j, v)} + ZEROS({c}, {j}, (u32)({n})) : any_u32(); __CPROVER_assume({x} <= {n});")
        self.fixed.add(x)
        return x

    def as_often(self, p, q, t, at):
        fixed = [x.t[0] == "array" and not self.g.vague(x.t) for x in (p, q)]
        if all(fixed):
            return super().as_often(p, q, t, at)
        if any(fixed):                                      # an array is known word by word, so the other one is looked at like that too. If it is as long, these are all it has
            p, q = (p, q) if fixed[0] else (q, p)
            (a, n), (_, m), (v, off), many = self.elements(p, at), self.elements(q, at), self.content(q), p.t[2]
            if many > 16:
                return self.hold("bool", f"{n} == {m} && nondet_bool()")
            x, y = self.fresh(), self.fresh()
            self.put(f"{self.g.c(t)} {x}[{many}]; bool {y} = {n} == {m};")
            for k in range(many):
                self.put(f"{x}[{k}] = {self.at(t, v, self.see(t, f'{off} + {k}u'))};")
            often = lambda b, k: " + ".join(f"(u32)({self.equal(t, f'{b}[{i}]', t, f'({a})[{k}]', at, 'alike')})" for i in range(many))
            for k in range(many):                           # each of them is there as often as here. Sums of products would say the same, and no proof would come through them
                self.put(f"{y} &= ({often(f'({a})', k)}) == ({often(x, k)});")
            return self.hold("bool", y)
        (v, lo, hi, n), (w, lo2, hi2, m), x = self.both_ends(p, t, at), self.both_ends(q, t, at), self.fresh()
        self.g.on("what", t)
        side = lambda v, lo, hi: f"{self.upto(t, v, hi, 'j')} - {self.upto(t, v, lo, 'j')}"
        self.put(f"bool {x} = {n} == {m}{'' if self.straight else ' && nondet_bool()'}; ITEMS({self.g.content(t)}, {x}, {side(v, lo, hi)} == {side(w, lo2, hi2)})")
        self.fixed.add(x)
        return x
