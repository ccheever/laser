"""A loop with a block, from the tree to the core that `blocks/Blocks/Core.lean` gives a meaning: LLP 0068.000.

What has no place in the core raises `Beyond`, and then the loop has no block. An expression is a tuple with its name first and the bits
of a lane second, and everything that has a name in the source, or a check, becomes a value of its own (`tmp`), so nothing is worked
out twice.

**Nobody proves this step.** The plain loop goes through it as well as its blocks, so a mistake in here is made on both sides, the proof succeeds, and the wrong thing ships.
So each function here follows the one of the same name in `body.py`, in the same order: `expr` gives a type of its own and takes the wanted one only as a hint for numbers, and `value` widens
what came out of it. `Seen` asks `body.py` for its opinion about each type, and tests/lowered.py compares what random loops do."""
import re

from body import Body
from generic import led, unsure
from names import ASSERT, CUT, FACTS, FIT, INDEX, SUM, bound
from program import BITS, fraction, holds, loan, real, say, vec, word
from reals import Numbers

ONE = ("lit", 1, 1)
COMPARE = {"eq", "ne", "lt", "le", "gt", "ge"}
AS = {"==": "eq", "!=": "ne", "<": "lt", "<=": "le", ">": "gt", ">=": "ge"}
OPS = {"+": "add", "-": "sub", "*": "mul", "&": "and", "|": "or", "^": "xor"}


class Beyond(Exception):
    """The core has no such thing."""


def lit(w, v):
    return "lit", w, v & (1 << w) - 1


def cut(s, v, a):
    return a if s == 0 and v == a[1] else lit(v, a[2] >> s) if a[0] == "lit" else ("cut", v, s, a)


def flip(c):
    return lit(1, 1 - c[2]) if c[0] == "lit" else c[3] if c[0] == "xor" and c[2] == ONE else ("xor", 1, ONE, c)


def both(a, b):
    return b if a == ONE else a if b == ONE else ("and", 1, a, b)


def compare(op, a, b):
    if op in ("eq", "ne"):
        e = "eq", 1, a, b
    else:
        e = ("lt", 1, a, b) if op in ("lt", "ge") else ("lt", 1, b, a)
    return flip(e) if op in ("ne", "ge", "le") else e

LANES = r"(u8|u16|u32|u64)x(\d+)"                          # those with a sign and those with floats have no blocks yet


def lanes(t):
    m = isinstance(t, str) and re.fullmatch(LANES, t)
    return ("vec", m[1], int(m[2])) if m else None


class Seen(Body):
    """A function compiled once more, to see which type each expression has there, and where each call leads: `x.f(a)`, and a function or a record for many types, whose types
    only body.py fills in. See `led` in generic.py."""
    calling = goes = None                                   # the call that is being compiled, until it is known what it calls, and then until its types are filled in

    def expr(self, e, want=None):
        got = super().expr(e, want)
        self.types[id(e)] = got[0]
        return got

    def span(self, s):
        got = super().span(s)
        self.types[id(s), "counts"] = got[0]
        return got

    def e_call(self, e, want=None):
        was, self.calling = self.calling, e
        try:
            return super().e_call(e, want)
        finally:
            self.calling = was

    def e_make(self, e, want=None):                         # this may be a call as well, and not the one that it is an argument of
        was, self.calling = self.calling, None
        try:
            return super().e_make(e, want)
        finally:
            self.calling = was

    def call(self, g, name, args, at):
        self.goes, self.calling = self.calling, None
        if self.goes:
            self.types[id(self.goes), "leads"] = name, args
        return super().call(g, name, args, at)

    def copy_for(self, g, d, args, at):
        e = self.goes
        new, left = super().copy_for(g, d, args, at)
        if e:
            self.types[id(e), "leads"] = new[2], left
        return new, left

    def meant(self, e, want):
        new = super().meant(e, want)
        if new is not e:
            self.types[id(e), "leads"] = new[2], None
        return new

    @staticmethod
    def of(g, d):
        if d[2] not in g.seen:
            aside = g.aside()
            b = Seen(aside, d)
            b.types = g.seen[d[2]] = {"copies": aside.copies}
            b.whole()
            if len(aside.errors) > len(g.errors):           # a line that is wrong would only be missing in here, and in the C too
                del g.seen[d[2]]
                raise aside.errors[len(g.errors)]
        return g.seen[d[2]]


class Lower(Numbers):
    """The steps of a plain body, or with `block` those of its block."""

    def __init__(self, g, loop, names, pieces, outer, hidden, types, gives, tmps, spots, block=False):
        self.spots = spots                                  # what the program says where it stops, by the numbers in the core
        self.g, self.names, self.pieces, self.outer, self.gives, self.tmps, self.block = g, dict(names), pieces, outer, gives, tmps, block
        self.hidden, self.types = hidden, types             # names that have no place in the core, and what `body.py` says
        self.steps, self.on, self.changed, self.deep = [], ONE, {}, 0
        self.names[loop[2]] = "u32", cut(0, 32, ("turn", 64))

    def hold(self, e, n=1):
        """A value of its own."""
        if e[0] in ("lit", "tmp"):
            return e
        self.tmps.append(e[1])
        self.steps.append(("tmp", len(self.tmps) - 1, n, e))
        return "tmp", e[1], len(self.tmps) - 1

    def spot(self, kind, at):
        code = at | kind << 24
        if code not in self.spots:
            self.spots.append(code)
        return self.spots.index(code)

    def need(self, c, kind, at):
        if c != ONE:
            self.steps.append(("need", self.on, self.spot(kind, at), c))

    def under(self, c, do):
        """What `do` checks counts only where `c` is so."""
        was, self.on = self.on, self.hold(both(self.on, c))
        try:
            return do()
        finally:
            self.on = was

    # Types. A record is one word, its first field lowest.
    def bits(self, t):
        if t == "bool":
            return 8
        if word(t):
            return BITS[t]
        n = self.g.size(t) if isinstance(t, tuple) and t[0] == "struct" else None
        if not n or n > 8:
            raise Beyond(f"the type {say(t)}")
        return 8 * n

    def lanes(self, t):
        return t[2] if vec(t) else 1

    def const(self, e):
        """The number that this is for `body.py`, too. It has no type yet."""
        return self.g.const(e, self.here)

    def here(self, n):
        return n in self.names or n in self.outer or n in self.pieces or n in self.hidden

    def free(self, e):
        return self.const(e) is not None and self.g.says(e, self.here) is None

    def known(self, e):
        """A number that is known now, also one with a name and a type: how far to shift, or how often to do something."""
        if e[0] == "name" and e[2] in self.names:
            t, x = self.names[e[2]]
            return x[2] if word(t) and t[0] == "u" and x[0] == "lit" else None
        return self.const(e)

    def fits(self, n, t):
        return Body.fits(self, n, t)

    def expr(self, e, want=None):
        """The type and the term. `want` is for a number without a type, and for nothing else."""
        n = self.const(e)
        own = None if n is None else self.g.says(e, self.here)
        if own:
            want = own
        elif own is not None:
            n = None
        if n is not None:
            if real(want):
                raise Beyond("a number with a fraction")
            got = want if word(want) and self.fits(n, want) else "u32" if 0 <= n < 1 << 32 else "u64" if n >= 0 else "i64"
            if not self.fits(n, got):
                raise Beyond("a number that fits no word")
            x = lit(BITS[got], n)
        else:
            got, x = getattr(self, "e_" + e[0], self.other)(e, want)
        if not self.block and self.types.get(id(e), got) != got:
            raise Beyond(f"what it takes for {say(got)}, and the plain loop for {say(self.types[id(e)])}. That is a mistake in the compiler")
        return got, x

    def value(self, e, t):
        """An expression that has to have type `t`. A smaller word grows, after it is worked out."""
        n = self.const(e) if self.free(e) else None
        if n is not None and not (word(t) and self.fits(n, t)):
            raise Beyond(f"{n} where {say(t)} should be")
        got, x = self.expr(e, t)
        if self.block and got != t and "struct" in (got[0], t[0]) and self.bits(got) == self.bits(t):
            return t, x                                     # a block sees a record as its word
        return t, self.fit(got, x, t)

    def fit(self, got, x, t):
        if got == t:
            return x
        if not holds(t, got) or got[0] != "u":
            raise Beyond(f"{say(got)} where {say(t)} should be")
        return cut(0, BITS[t], x)

    def alike(self, t, x, t2, y):
        """Two values as one type: the wider one, if both are words."""
        return (t, x, self.fit(t2, y, t)) if t == t2 or holds(t, t2) else (t2, self.fit(t, x, t2), y)

    def beside_it(self, a, b):
        """What only floats take from what stands behind them."""
        return None

    def odd_one(self, e):
        return False

    def other(self, e, t):
        raise Beyond(f"`{e[0]}` in an expression")

    def e_bool(self, e, t):
        return "bool", lit(1, int(e[2]))

    def e_name(self, e, t):
        if e[2] in self.changed:
            return self.changed[e[2]]
        if e[2] in self.names:
            return self.names[e[2]]
        if e[2] in self.outer:
            x, ty = self.outer[e[2]]
            return ty, ("var", BITS.get(ty, 1), x)
        raise Beyond(f"the name {e[2]}")

    def e_pick(self, e, want):
        _, _, cond, a, b = e
        c, sides = self.hold(self.value(cond, "bool")[1]), {}
        for k, x in self.two_sides(a, b):
            sides[k] = self.under(flip(c) if k else c, lambda: self.expr(x, want))
            want = self.from_side(a if k else b, x, sides[k][0]) or want or sides[k][0]
        t, x, y = self.alike(*sides[0], *sides[1])
        return t, ("pick", x[1], c, x, y)

    def e_un(self, e, want):
        _, _, op, x = e
        if op == "!":
            return "bool", flip(self.value(x, "bool")[1])
        t, c = self.expr(x, want)
        if op == "~" and (word(t) or vec(t)):
            return t, ("xor", c[1], lit(c[1], -1), c)
        raise Beyond("a sign")

    def e_bin(self, e, want):
        _, at, op, l, r = e
        if op in ("&&", "||"):
            a = self.hold(self.value(l, "bool")[1])
            b = self.under(a if op == "&&" else flip(a), lambda: self.value(r, "bool"))[1]
            return "bool", both(a, b) if op == "&&" else ("or", 1, a, b)
        if op in ("<<", ">>", "<<%"):
            t, x = self.expr(l, want)
            return t, self.shifted(op, t, x, r)
        ask = want if word(want) and op not in AS else None
        if self.loose(l) and not (fraction(l) and self.const(r) is not None):       # a number takes the type of what is next to it
            t2, y = self.expr(r, ask)
            t, x = self.expr(l, t2)
        else:
            t, x = self.expr(l, ask)
            t2, y = self.expr(r, t)
        if vec(t) or vec(t2):
            if t != t2 or op not in ("+%", "-%", "*%", "&", "|", "^"):
                raise Beyond(f"{op} on lanes")
            return t, (OPS[op[0]], x[1], x, y)
        if t == t2 == "bool" and op in ("==", "!="):
            return "bool", compare(AS[op], x, y)
        if not (word(t) and word(t2)) or "i" in (t[0], t2[0]):
            raise Beyond(f"{say(t)} {op} {say(t2)}")
        t, x, y = self.alike(t, x, t2, y)
        return ("bool", compare(AS[op], x, y)) if op in AS else (t, self.worked(op, t, x, y, at))

    def shifted(self, op, t, x, far):
        n = self.known(far)
        if n is None or not 0 <= n < x[1] or op == "<<" or not (word(t) or vec(t)) or op == ">>" and (t[1] if vec(t) else t)[0] == "i":
            raise Beyond(f"{op} on {say(t)}, or by something unknown")
        return ("cut", x[1], n, x) if op == ">>" else ("mul", x[1], x, lit(x[1], 1 << n))

    def worked(self, op, t, x, y, at):
        """What an operator gives for two words of one type."""
        if not word(t) or t[0] == "i" or op not in ("+", "-", "*", "+%", "-%", "*%", "&", "|", "^"):
            raise Beyond(f"{op} on {say(t)}")
        w = BITS[t]
        if op not in ("+", "-", "*"):
            return OPS[op[0]], w, x, y
        x, y = self.hold(x), self.hold(y)
        if op == "+":
            z = self.hold(("add", w, x, y))
            self.need(flip(("lt", 1, z, x)), SUM, at)
        elif op == "-":
            z = "sub", w, x, y
            self.need(flip(("lt", 1, x, y)), SUM, at)
        else:
            z = self.hold(("mul", 2 * w, cut(0, 2 * w, x), cut(0, 2 * w, y)))
            self.need(("eq", 1, cut(w, w, z), lit(w, 0)), SUM, at)
            z = cut(0, w, z)
        return z

    def e_dot(self, e, t):
        if e[3] == "len" and e[2][0] == "name" and e[2][2] in self.pieces:
            return "u32", cut(0, 32, ("len", 64, self.pieces[e[2][2]][0]))
        got, x = self.expr(e[2])
        if not isinstance(got, tuple) or got[0] != "struct":
            raise Beyond(f".{e[3]}")
        at = 0
        x = self.hold(x)
        for name, ty in self.fields(got):
            w = self.bits(ty)
            if at % w:
                raise Beyond("a record with a gap")
            if name == e[3]:
                return ty, cut(at, w, x) if ty != "bool" else compare("ne", cut(at, 8, x), lit(8, 0))
            at += w
        raise Beyond(e[3])

    def fields(self, t):
        return self.g.fields(t)

    def e_make(self, e, t):
        if not isinstance(e[2], str) or self.g.decls.get(e[2], " ")[0][:3] == "any":
            got = led(self.g, self.types, e)
            if not got:
                raise Beyond("something for many types")
            e = *e[:2], got[0], *e[3:]
        if self.g.decls.get(e[2], " ")[0] in ("fn", "pub", "extern"):
            return self.e_call(("call", e[1], ("name", e[1], e[2]), [("label", x[1], n, x) for n, x in e[3]]), t)
        ty, given, out = ("struct", e[2]), {}, None
        fields = dict(self.fields(ty))
        if set(fields) != {n for n, _ in e[3]}:
            raise Beyond("a record without all of its fields")
        for n, x in e[3]:                                   # in the order in which they were written
            given[n] = self.hold(self.value(x, fields[n])[1])
        for n, ft in fields.items():
            x = cut(0, 8, given[n]) if ft == "bool" else given[n]
            out = x if out is None else ("cat", x[1] + out[1], x, out)
        if out is None or out[1] != self.bits(ty):
            raise Beyond("a record with a gap")
        return ty, out

    # Memory: `i`, and `i` with a number that is known.
    def piece(self, e):
        if e[0] != "name" or e[2] not in self.pieces:
            raise Beyond("an array that is no argument")
        return self.pieces[e[2]]

    def far(self, e):
        """A distance, like `k * 16` in a loop that is written out. It stays far below what a `u32` holds."""
        n = self.const(e)
        if n is None and e[0] == "bin" and e[2] in ("+", "*") and None in (self.const(e[3]), self.const(e[4])):      # what two known numbers give would be known, if it did fit their type
            a, b = self.far(e[3]), self.far(e[4])
            n = None if a is None or b is None else a + b if e[2] == "+" else a * b
        elif n is None and e[0] == "name" and e[2] in self.names and self.names[e[2]][0] == "u32":      # a smaller word could be too small for the sum
            n = self.known(e)
        return n if n is not None and 0 <= n < 1 << 31 else None

    def off(self, e):
        if e[0] == "name" and e[2] in self.names and self.names[e[2]][1] == cut(0, 32, ("turn", 64)):
            return 0
        if e[0] == "bin" and e[2] == "+" and self.far(e[4]) is not None and (n := self.off(e[3]) + self.far(e[4])) < 1 << 28:      # 2 GB: see HALVES in rt.h
            return n
        raise Beyond("an element whose distance from the turn is not known")

    def load(self, e, i, n):
        p, t = self.piece(e[2])
        self.tmps.append(self.bits(t))
        self.steps.append(("load", self.on, self.spot(INDEX if e[0] == "at" else CUT, e[1]), len(self.tmps) - 1, n, p, self.off(i)))
        x = "tmp", self.tmps[-1], len(self.tmps) - 1
        return t, compare("ne", x, lit(8, 0)) if t == "bool" else x

    def e_at(self, e, t):
        if e[2][0] != "name" or e[2][2] not in self.pieces:     # one lane of a vector
            v, x = self.expr(e[2])
            n = self.known(e[3])
            if not vec(v) or n is None or not 0 <= n < v[2]:
                raise Beyond("a lane that is not known")
            x = self.hold(x, v[2])
            return v[1], ("mix", x[1], v[2], (n,), x, x)
        return self.load(e, e[3], 1)

    def e_as(self, e, t):
        got, x = self.expr(e[2])
        to = lanes(e[3])
        if not (vec(got) and to) or BITS[got[1]] * got[2] != BITS[to[1]] * to[2]:
            raise Beyond("this `as`")
        while x[1] < BITS[to[1]]:
            x = "join", 2 * x[1], x
        while x[1] > BITS[to[1]]:
            x = "half", x[1] // 2, x
        return to, x

    def e_call(self, e, t):
        _, at, f, args = e
        if f[0] == "dot" or f[0] == "name" and self.g.decls.get(f[2], " ")[0] == "anyfn":
            got = led(self.g, self.types, e)
            if not got and f[0] == "dot":
                return self.method(f, args)
            if not got:
                raise Beyond(f"a call of {f[2]}, which is for many types")
            f, args = ("name", at, got[0]), got[1]
        if f[0] != "name":
            raise Beyond("a call")
        name = f[2]
        if unsure(self.g, name, at):
            raise Beyond(f"a call of {name} in the library")
        if name in self.g.raw:
            raise Beyond(f"{name}, whose instructions nobody has looked at")
        d = self.g.decls.get(name)                          # it comes before everything that the language calls so
        to = None if d else lanes(name)
        if to:
            if args[0][0] == "cut":                         # so many elements from here on
                _, _, what, i, n, plus = args[0]
                if not plus or self.known(n) != to[2]:
                    raise Beyond("a piece of another length")
                ty, x = self.load(args[0], i, to[2])
                if x[1] != BITS[to[1]]:
                    raise Beyond("elements of another size")
                return to, x
            if args[0][0] == "list":
                raise Beyond("a list of lanes")
            if len(args) != 1:
                raise Beyond("a piece that may be shorter")
            x = self.value(args[0], to[1])[1]
            return to, x if x[0] == "lit" else ("splat", BITS[to[1]], to[2], self.hold(x))
        if name in BITS and not d:
            got, x = self.expr(args[0])
            w = BITS[name]
            if got == "bool":
                return name, cut(0, w, x)
            if not word(got) or "i" in (got[0], name[0]):
                raise Beyond(f"{name} of {say(got)}")
            if w < x[1]:
                x = self.hold(x)
                self.need(("eq", 1, cut(w, x[1] - w, x), lit(x[1] - w, 0)), FIT, at)
            return name, cut(0, w, x)
        if not d or d[0] != "fn" or self.deep > 8 or len(args) != len(d[3]):
            raise Beyond(f"a call of {name}")
        given = {}
        for (mode, n, ty), a in zip(self.g.params(d), args):
            a = a[3] if a[0] == "label" and a[2] == n else a
            if a[0] in ("edit", "shared", "label") or mode != "read" or loan(ty):
                raise Beyond("a call that changes something, or that takes a list")
            x = self.value(a, ty)[1]
            given[n] = ty, x if x[0] == "lit" else self.hold(x, self.lanes(ty))
        body, gives, keep = [s for s in d[5] if s[0] not in FACTS], self.g.type(d[4], d[1]), (self.names, self.changed, self.outer, self.pieces, self.hidden, self.types)
        self.names, self.changed, self.outer, self.pieces, self.hidden = given, {}, {}, {}, set()        # in there, nothing of out here has a name
        self.types, self.deep = {} if self.block else Seen.of(self.g, d), self.deep + 1
        try:
            for s in body[:-1]:
                if s[0] != "let":
                    raise Beyond(f"`{s[0]}` in {name}")
                self.stmt(s)
            if not body or body[-1][0] != "return" or body[-1][2] is None:
                raise Beyond(f"{name} ends without a value")
            return self.value(body[-1][2], gives)
        finally:
            (self.names, self.changed, self.outer, self.pieces, self.hidden, self.types), self.deep = keep, self.deep - 1

    def method(self, f, args):
        t, x = self.expr(f[2])
        name = f[3]
        if not vec(t):
            raise Beyond(f".{name}()")
        w, n = BITS[t[1]], t[2]
        if name in COMPARE:
            y = self.value(args[0], t)[1]
            return t, ("pick", w, compare(name, x, y), lit(w, -1), lit(w, 0))
        if name in ("evens", "odds", "even_pairs", "odd_pairs"):
            y, first = self.value(args[0], t)[1], name.startswith("odd")
            pick = [i for k in range(0, n, 2) for i in (k + first, n + k + first)] if "pairs" in name else [i + first for i in range(0, 2 * n, 2)]
            return t, ("mix", w, n, tuple(pick), self.hold(x, n), self.hold(y, n))
        if name not in ("any", "first", "sum", "total"):
            raise Beyond(f".{name}()")
        x = self.hold(x, n)
        if name == "any":
            return "bool", ("any", 1, n, compare("ne", x, lit(w, 0)))
        if name == "first":
            return "u32", ("first", 32, n, compare("ne", x, lit(w, 0)))
        return (t[1], ("sum", w, n, x)) if name == "sum" else ("u64", ("sum", 64, n, cut(0, 64, x)))

    # Statements.
    def stmt(self, s):
        getattr(self, "s_" + s[0], self.beyond)(s)

    def beyond(self, s):
        raise Beyond("a name for an element, as in `for x in xs`. Write `for i in 0..<xs.len` and `xs[i]`" if s[0] == "place" else f"`{s[0]}`")

    def s_let(self, s):
        _, at, name, t, e, other = s
        if other or e is None or e[0] == "name" and e[2] == "unset":
            raise Beyond(f"a `{s[0]}` with an `else`" if other else f"{name}, which starts without a value")
        t, x = self.value(e, self.g.type(t, at)) if t else self.expr(e)
        self.names[name] = t, self.hold(x, self.lanes(t))
        self.changed.pop(name, None)

    s_var = s_let

    def s_assert(self, s):
        self.need(self.value(s[2], "bool")[1], ASSERT, s[1])

    def s_pass(self, s):
        """It does nothing."""

    def inside(self, stmts):
        """What gets a name in there loses it at the end."""
        names = set(self.names)
        for x in stmts:
            self.stmt(x)
        self.names = {n: x for n, x in self.names.items() if n in names}

    def s_if(self, s):
        c = self.hold(self.value(s[2], "bool")[1])
        for side, on in ((s[3], c), (s[4], flip(c))):
            if side:
                self.under(on, lambda: self.inside(side))

    def s_for(self, s):
        _, _, name, lo, hi, body = s
        if self.known(lo) is None or self.known(hi) is None or self.known(hi) - self.known(lo) > 64:
            raise Beyond("a loop in the loop")
        if self.const(lo) is not None and self.const(hi) is None:
            t, y = self.expr(hi)
            x = self.value(lo, t)[1]
        else:
            t, x = self.expr(lo)
            t, x, y = self.alike(t, x, *self.expr(hi, t))
        if t[0] == "i":
            raise Beyond("a loop in the loop that counts with a sign")
        if x[0] != "lit" or y[0] != "lit":                  # `TWO + 1`, where TWO has a type: that is worked out, and may not fit
            raise Beyond("a loop in the loop with an end that is worked out")
        was = self.names.get(name)
        for k in range(x[2], y[2]):
            self.names[name] = t, lit(BITS[t], k)
            self.inside(body)
        self.names.pop(name, None)
        if was:
            self.names[name] = was

    def s_return(self, s):
        if s[2] is None:
            raise Beyond("a return without a value")
        self.steps.append(("ret", self.on, self.hold(self.value(s[2], self.gives)[1])))

    def s_set(self, s):
        """The value comes first, then the place, and then the operator."""
        _, at, to, op, e = s
        shift = op in ("<<=", ">>=", "<<%=")
        if to[0] == "name":
            t, x = self.e_name(to, None)
            y = None if shift else self.value(e, t)[1]
            new = y if op == "=" else self.shifted(op[:-1], t, x, e) if shift else self.worked(op[:-1], t, x, y, at)
            if to[2] in self.outer and not self.block:
                self.steps.append(("set", self.on, self.outer[to[2]][0], new))
            else:                                           # a name of the turn, or of a block, which changes nothing before its end
                new = self.hold(new if self.on == ONE else ("pick", x[1], self.on, new, x), self.lanes(t))
                (self.changed if to[2] in self.outer else self.names)[to[2]] = t, new
            return
        if to[0] not in ("at", "cut") or op != "=" and to[0] == "cut":
            raise Beyond("this change")
        p, t = self.piece(to[2])
        n = 1 if to[0] == "at" else self.known(to[4]) if to[5] else None
        if n is None:
            raise Beyond("a piece of unknown length")
        x = None if shift else self.hold(self.value(e, t if to[0] == "at" else ("vec", f"u{self.bits(t)}", n))[1], n)
        if op != "=":
            had = self.load(to, to[3], 1)[1]
            x = self.shifted(op[:-1], t, had, e) if shift else self.worked(op[:-1], t, had, x, at)
        x = cut(0, 8, x) if t == "bool" else x
        self.steps.append(("store", self.on, self.spot(INDEX if to[0] == "at" else CUT, to[1]), p, n, self.off(to[3]), self.hold(x, n)))

    def run(self, body):
        for s in body:
            if s[0] not in FACTS:
                self.stmt(s)
        for n, (t, x) in self.changed.items():
            self.steps.append(("set", ONE, self.outer[n][0], x))
        return self.steps


def text(e):
    """An expression as the checker reads it."""
    op, w, *a = e
    if op == "lit":
        return f"lit {w} {a[0]}"
    if op in ("var", "tmp", "len"):
        return f"{op} {a[0]}"
    if op == "turn":
        return op
    if op == "cut":
        return f"cut {a[0]} {w} {text(a[1])}"
    if op == "half":
        return f"half {w} {text(a[0])}"
    if op == "splat":                                       # one word in all lanes
        return f"mix 1 {a[0]} {'0 ' * a[0]}{text(a[1])} {text(a[1])}"
    if op == "mix":
        return f"mix {a[0]} {len(a[1])} {' '.join(map(str, a[1]))} {text(a[2])} {text(a[3])}"
    if op in ("any", "sum"):
        return f"{op} {a[0]} {text(a[1])}"
    if op == "first":
        return f"first {a[0]} {w} {text(a[1])}"
    return " ".join([op, *map(text, a)])


def line(s):
    return " ".join([s[0], *(text(x) if isinstance(x, tuple) else str(x) for x in s[1:])])


def loop_of(d):
    """The one loop of a function that may have blocks, and what comes before it."""
    at = [k for k, s in enumerate(d[5]) if s[0] == "for"]
    if len(at) != 1:
        raise Beyond("not one loop but " + str(len(at)))
    return d[5][:at[0]], d[5][at[0]]


class Program:
    """A plain loop with its blocks, in the core. `parts` has the turns of each, from the largest on, and what the author wrote for them, or
    None for the compiler's own."""

    def __init__(self, g, d, parts, first=0):
        before, loop = loop_of(d)
        self.pieces, self.outer, self.tmps, self.spots, self.first, hidden, edits = {}, {}, [], [], first, set(), set()
        self.gives, self.d, self.loop = g.type(d[4], d[1]), d, loop
        if self.gives and not (word(self.gives) or self.gives == "bool"):
            raise Beyond("a function that gives more than a word")
        make = lambda block: Lower(g, loop, {}, self.pieces, self.outer, hidden, types, self.gives, self.tmps, self.spots, block)
        types = Seen.of(g, d)
        self.bits = make(False).bits
        if types.get((id(loop), "counts"), "u32") != "u32":
            raise Beyond(f"a loop that counts with {types[id(loop), 'counts']} and not with u32")
        for mode, n, t in g.params(d):
            if mode == "shared" or not (loan(t) or word(t) or t == "bool"):
                hidden.add(n)
            elif loan(t):
                self.pieces[n] = len(self.pieces), t[-1]
            else:
                self.outer[n] = len(self.outer), t
                edits |= {len(self.outer) - 1} if mode == "edit" else set()
        for s in before:
            if s[0] in ("let", "var"):
                t = g.type(s[3], s[1])
                if not (word(t) or t == "bool"):
                    raise Beyond(f"{s[2]} needs a type here")
                self.outer[s[2]] = len(self.outer), t
            else:
                hidden |= bound(s) | {x for x in s if isinstance(x, str)}     # whatever name it may give to something
        self.body = make(False).run(loop[5])
        if any(s[0] == "ret" for s in self.body) and any(s[0] == "set" and s[2] in edits for s in self.body):
            raise Beyond("a word of the caller that changes in a loop with a `return`. Change one of your own, and store it at the end")      # the core doesn't say what is in it then
        self.parts = [(k, make(True).run(b) if b else None) for k, b in sorted(parts, key=lambda p: (-p[0], p[1] is None))]
        self.early = bool(parts) and not any(s[0] in ("set", "store") for s in self.body)

    def named(self, say):
        """A message of the checker with the names from the source."""
        names = {i: n for n, (i, _) in self.outer.items()}, {i: n for n, (i, _) in self.pieces.items()}
        say = re.sub(r"\bvar (\d+)", lambda m: names[0][int(m[1])], re.sub(r"^not read: uncaught exception: (?=\d+: the block)", "", say))
        return re.sub(r"\bmem (\d+) (\d+)", lambda m: f"{names[1][int(m[1])]}[i{f' + {m[2]}' if m[2] != '0' else ''}]", say)

    def text(self):
        w = lambda name, l: f"{name} {len(l)} {' '.join(map(str, l))}\n"
        steps = lambda l: "\n".join(map(line, l)) + "\n"
        return (w("vars", [BITS.get(t, 1) for _, t in self.outer.values()]) + w("tmps", self.tmps) + w("mems", [self.bits(t) for _, t in self.pieces.values()])
                + f"gives {BITS.get(self.gives, 1)}\nfirst {self.first}\nbody\n" + steps(self.body)
                + "".join(f"block {k}\n{steps(b)}" if b else f"own {k}\n" for k, b in self.parts) + ("early\n" if self.early else "end\n"))
