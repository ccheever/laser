"""Plain loops many turns at a time, without a word from the author: LLP 0068.007.

A check is a way out of a loop, and Clang makes no vectors of a loop with a way out. So before a plain loop stands a call of a function that does as many of its turns as
it can, in blocks. In there nothing stops: a flag says that the loop would have been left in this block. Then the block never happened, and the loop as it was written,
which always follows, goes on from there and stops, or returns, by itself.

This file only says what a turn does, in the small core that `blocks/Blocks/Ahead.lean` gives a meaning. The checker there looks at it and prints the C, and it is
proved that such blocks do what the plain turns do, for all loops at once. **So what has to be right here is one thing: if a turn of the core goes on, then the turn that the
author wrote goes on too, and leaves the same behind.** tests/loops.py is about that. What has no place in the core raises `Beyond`, and the loop stays plain."""
import hashlib
import re
import subprocess as sp

from generic import given, led, ours, unsure
from judge import TOOL
from names import FACTS, Name, leaves, meet, nodes, only_looks
from program import BITS, REALS, cid, fraction, holds, lanes, listed, loan, long_, number, promise, real, vec, word
from reals import MATH, Numbers, gives, ordered
from rows import folds, hidden, of_some, right_with
from special import WORDS, word_text
from syntax import Wrong

LARGE, SMALL = 64, 16                                       # turns of a block. Clang makes no vectors of fewer than 16
MUCH = 60                                                   # turns that work out more than this win nothing
STEPS, DEEP = 300, 8                                        # a turn with more than this stays plain, and so does one with more calls in each other
INSIDE = "_in"                                              # a function that promises `no call` has its loops in itself
FAR = 1 << 61                                               # no turn has a number like this, so `i + 64` always fits, and so does the distance to the end of an array that begins as far behind
NO, YES = ("c", "bool", 0), ("c", "bool", 1)


class Beyond(Exception):
    """This loop stays as it was written, and why."""


class Again(Exception):
    """A variable that is only added to, it seemed, and then somebody reads it. So all once more, knowing that."""


class Slot:
    """Something that has a value in a turn. A value is a term, or a dict or a list of values for a record or an array.

    Terms: ("c", type, value) is known now, ("t", n) this turn has worked out, ("v", n) is from before the loop, ("i", n) is the number of the turn and n more,
    ("i", n, x) is that and x more, which is the same in each turn, and ("lazy", cell, way, type) nobody has asked for yet."""

    def __init__(self, t, value):
        self.t, self.value = t, value


class Var(Slot):
    """A variable from outside the loop. `adds` has what is added to it, as long as that is all that happens to it."""

    def __init__(self, n, t, p, fixed):
        super().__init__(t, ("v", n))
        self.n, self.p, self.fixed, self.adds, self.seen = n, p, fixed, [], False
        self.shift = self.most = None                       # see Turn.shifted


class Cell(Slot):
    """The element `i + off` of an array from outside the loop."""

    def __init__(self, t, p, base, size, off, n):
        super().__init__(t, ("lazy", n, (), t))
        self.key, self.p, self.base, self.size, self.off = (p.root, p.way, base), p, base, size, off


class Ref:
    """A place in a slot."""

    def __init__(self, slot, t, way=()):
        self.slot, self.t, self.way = slot, t, way


class Function:
    """A call that is being followed: what it gives, and when it has ended."""

    def __init__(self, gives, ret):
        self.gives, self.ret = gives, ret


def inside(r, k):
    """The C for this part of a variable."""
    return f"{r.c}.{cid(k)}" if r.t[0] == "struct" else f"{r.c}.{k}" if r.t[0] == "or" else f"{r.c}.a[{k}]"


class Turn(Numbers):
    """What one turn of a loop does."""

    def __init__(self, outer, s, t, carried):
        self.b, self.g, self.t, self.carried = outer, outer.g, t, carried
        self.steps, self.tmps, self.made, self.defs, self.raw, self.stills = [], [], {}, [], {}, {}
        self.vars, self.cells, self.pieces, self.masks, self.spans, self.sized, self.typed = {}, {}, {}, {}, {}, {}, {}
        self.where = outer.d                                # whose lines these are
        self.env, self.path, self.fn, self.deep, self.done, self.orelse = {s[2]: Ref(Slot(t, ("i", 0)), t)}, YES, None, 0, [NO], None
        self.guards, self.low, self.high = [], 0, {}        # what has to be so before the first turn, and how far the number of a turn is counted up or down
        self.leaving = self.flags = self.partly = self.few = False      # `partly`: the loop as it was written may do more than the steps say. `few`: a list that it goes along has only few elements
        self.block(s[5])
        self.ends()

    # Steps.
    def step(self, *what):
        if len(self.steps) >= STEPS:
            raise Beyond("a turn does too much")
        self.steps.append(what)

    def tmp(self, t, e, key):
        """A value of its own, made once."""
        if key not in self.made:
            self.tmps.append(self.c(t))
            self.defs.append(e)
            self.step("tmp", len(self.tmps) - 1, e)
            self.made[key] = "t", len(self.tmps) - 1
        return self.made[key]

    def c(self, t):
        return "u32" if self.g.flat(t) else t

    def op(self, t, text, *args):
        """An operation of C, with its operands as `$0` and `$1`. The text has to say all that this depends on, and it may not go wrong for any operand."""
        args, raw = [self.at_hand(x) for x in args], text
        for k, x in enumerate(args):
            if x[0] == "c":
                text, args[k] = text.replace(f"${k}", self.literal(x)), None
        t2 = self.c(t)
        a, b = [*[x if x is not None else 0 for x in args], 0, 0][:2]
        assert "i" not in (a and a[0], b and b[0]), "the number of a turn has to be a word first"
        x = self.tmp(t, ("op", BITS.get(t2, 1) if t2[0] in "ub" else 0, text, a, b), ("op", t2, text, a, b))
        self.raw.setdefault(x[1], raw)
        return x

    def literal(self, x):
        _, t, v = x
        if real(t):
            return f"({v})"
        t = self.c(t)
        return str(v) if t == "bool" else "INT64_MIN" if v == -(1 << 63) else f"(({t}){v}{'ull' if v >= 0 else 'll'})"

    def flip(self, c):
        if c in (NO, YES):
            return YES if c == NO else NO
        d = self.how(c)
        return d[3] if d[0] == "op" and d[2] == "!$0" else self.op("bool", "!$0", c)

    def how(self, x):
        """What a turn has worked this out from."""
        return self.defs[x[1]] if x[0] == "t" else ("",)

    def both(self, a, b):
        return NO if NO in (a, b) else b if a == YES else a if b == YES or a == b else NO if self.other_way(a, b) else self.op("bool", "$0&$1", a, b)

    def either(self, a, b):
        return YES if YES in (a, b) else b if a == NO else a if b == NO or a == b else YES if self.other_way(a, b) else self.op("bool", "$0|$1", a, b)

    def other_way(self, a, b):
        """Is one of these conditions the other one with `not` before it?"""
        return any(d[0] == "op" and d[2] == "!$0" and d[3] == y for x, y in ((a, b), (b, a)) for d in [self.how(x)])

    def one_side(self, x, c, holds):
        """This term, for a place where `c` holds, or where it doesn't: after `if c: x = 1` and `else: x = 2` nobody can see what `x` was."""
        d = self.how(x)
        if d[0] != "pick" or c in (NO, YES) or c != d[1] != self.flip(c):
            return x
        return d[2 if (c == d[1]) == holds else 3]

    def choice(self, t, c, a, b):
        """One of two terms."""
        a, b = self.at_hand(a), self.at_hand(b)
        a, b = self.one_side(a, c, True), self.one_side(b, c, False)
        if c in (NO, YES) or a == b:
            return b if c == NO else a
        a, b = self.plain(t, a), self.plain(t, b)
        if t == "bool" and (a[0] == "c" or b[0] == "c"):
            return self.either(c, b) if a == YES else self.both(c, a) if b == NO else self.both(self.flip(c), b) if a == NO else self.either(self.flip(c), a)
        return of_some(self, t, c, a, b) or self.tmp(t, ("pick", c, a, b, t), ("pick", c, a, b, t))

    def merge(self, t, c, a, b):
        """One of two values of any type."""
        if c in (NO, YES) or a == b:
            return b if c == NO else a
        if self.flat(t):
            return self.choice(t, c, a, b)
        a, b = self.opened(t, a), self.opened(t, b)
        parts = self.parts(t)
        return {k: self.merge(x, c, a[k], b[k]) for k, x in parts}

    # Values with parts.
    def flat(self, t):
        return number(t) or t == "bool" or self.g.flat(t)

    def parts(self, t):
        """The names of what is in there, and their types."""
        if isinstance(t, tuple) and t[0] == "struct" and not self.g.story(t):
            return self.g.fields(t)
        if isinstance(t, tuple) and t[0] == "array" and t[2] <= 16:
            return [(k, t[1]) for k in range(t[2])]
        if isinstance(t, tuple) and t[0] == "or":
            return [("why", "u32"), *([("x", t[1])] if t[1] else [])]
        raise Beyond("a turn copies something that is more than a small record")

    def opened(self, t, x):
        """A value with parts, as a dict of them."""
        if isinstance(x, dict):
            return x
        if t[0] == "or":
            raise Beyond("an array of what may have failed")
        return {k: ("lazy", x[1], (*x[2], k), u) for k, u in self.parts(t)}

    def zero(self, t):
        if self.flat(t):
            return "c", t, "0.0f" if t == "f32" else "0.0" if t == "f64" else 0
        return {k: self.zero(x) for k, x in self.parts(t)}

    # Memory.
    def at_hand(self, x):
        """A term that is no longer lazy."""
        if x[0] != "lazy":
            return x
        _, n, way, t = x
        cell = list(self.cells.values())[n]
        whole = self.whole(cell.t)
        if whole:
            w = self.load(cell, "whole", whole)
            k, f = 8 * self.bytes(cell.t, way), self.c(t)
            return self.op(t, f"($0>>{k}&255)!=0" if t == "bool" else f"of_bits_u{f[1:]}((u{f[1:]})($0>>{k}))" if real(t) else f"({f})($0>>{k})", w)
        if t == "bool":
            return self.op("bool", "$0!=0", self.load(cell, way, "u8"))
        if self.g.flat(t):                                  # a case is a small word in memory
            return self.op("u32", "(u32)$0", self.load(cell, way, self.g.tag(t)))
        return self.load(cell, way, t)

    def whole(self, t):
        """A small record is one word in memory, as Clang makes vectors of that."""
        size = self.g.size(t) if isinstance(t, tuple) and not self.g.flat(t) else None
        return f"u{8 * size}" if size in (2, 4, 8) else None

    def whole_lot(self, t):
        """Is this more than a word?"""
        return isinstance(t, tuple) and not self.g.flat(t)

    def bytes(self, t, way):
        """Where a part begins that is nothing but words."""
        at = 0
        for k in way:
            for n, x in self.parts(t):
                if n == k:
                    t = x
                    break
                at += self.g.size(x)
        return at

    def piece(self, cell, way, t):
        """The memory of one part of all elements."""
        if self.g.device(cell.t):
            raise Beyond("what a device holds isn't there in what ships")
        key = cell.key, way
        if key not in self.pieces:
            c = self.g.at(cell.t)
            if way in ("whole", ()):
                where, far, what = [f"({t}_ *){cell.base}", "", ""], "0", c
            else:
                path = ".".join(f"a[{k}]" if isinstance(k, int) else k[1] if isinstance(k, tuple) else cid(k) for k in way)
                where, far = [f"({t}_ *)((u8_ *)", cell.base, f" + __builtin_offsetof({c}, {path}))"], f"sizeof({c})"
                where = where if self.g.takes(cell.t) >> 20 == 0 else ["".join(where), "", ""]
                what = f"(({c} *)0)->{path}"
            self.sized[f"_Static_assert(sizeof({what}) == sizeof({t}), \"a turn reads what lies there\");"] = 1
            self.pieces[key] = len(self.pieces), t, far, where, cell.size
        return self.pieces[key][0]

    def load(self, cell, way, t):
        p = self.piece(cell, way, t)
        key = "load", p, cell.off
        if key not in self.made:
            self.tmps.append(t)
            self.defs.append(("load",))
            self.step("load", len(self.tmps) - 1, p, cell.off)
            self.made[key] = "t", len(self.tmps) - 1
        return self.made[key]

    # Conditions.
    def live(self):
        """Which turns get here. If a part of a `let … else` has failed, what stands behind that part doesn't happen any more."""
        c = self.path if self.orelse in (None, NO) else self.both(self.path, self.flip(self.orelse))
        for d in self.done:
            c = self.both(c, self.flip(d))
        return c

    def under(self, c, job):
        was, self.path = self.path, self.both(self.live(), c)
        try:
            return job()
        finally:
            self.path = was

    def need(self, bad, w=32, t="bool"):
        """The loop is left if this is so, or with `let … else` that is one more reason for what stands behind the `else`. It may be a word, where all but 0 is a yes."""
        if t != "bool" and self.orelse is None:
            self.flags = True
            return self.step("stop", w, self.choice(t, self.live(), bad, ("c", t, 0)))
        c = self.both(self.live(), bad if t == "bool" else self.op("bool", "$0!=0", bad))
        if self.orelse is not None:
            self.orelse = self.either(self.orelse, c)
        elif c == YES:
            raise Beyond("each turn would stop")
        elif c != NO:
            self.flags = True
            self.step("stop", max(8, w), c)

    def settled(self, *what):
        """This has to be so before the first turn of a block, so what an `else` does about it stands in no step."""
        self.guards += what
        self.partly = self.partly or self.orelse is not None

    def leave(self):
        """On to the loop as it was written, which will do whatever stands here."""
        self.leaving, was, self.orelse = True, self.orelse, None        # not to the `else` that may be around it
        self.need(YES)
        self.orelse = was

    # Names and places.
    def here(self, name):
        return self.env.get(name) or (self.b.find(name) if self.fn is None else None)

    def const(self, e):
        return self.g.const(e, self.here)

    def free(self, e):
        """Is this a number that takes the type of what is next to it?"""
        return self.const(e) is not None and self.g.says(e, self.here) is None

    def is_case(self, e):
        return e[0] == "dot" and e[2][0] == "name" and not self.here(e[2][2]) and self.g.decls.get(e[2][2], [""])[0] == "enum"

    def ref(self, e):
        """A place: a `Ref` in a slot, or a `Name` outside of the loop."""
        kind = e[0]
        if kind == "name":
            got = self.here(e[2])
            if got:
                if isinstance(got, Name) and (got.t == "?" or got.more):
                    raise Beyond(f"{e[2]} may be one of several pieces")
                return got
            d = self.g.decls.get(e[2], [""])
            if d[0] == "const":
                t, c = self.g.table(d)
                return Name(t, c, "read")
            raise Beyond(f"the name {e[2]}")
        if kind == "dot" and not self.is_case(e):
            return self.field(self.ref(e[2]), e[3])
        if kind == "at":
            return self.element(self.ref(e[2]), e[3], e[1])
        if kind in ("cut", "as"):
            raise Beyond("it uses a piece of an array, or sees something as other words")
        t, x = self.expr(e)
        return Ref(Slot(t, x), t)

    def field(self, r, name):
        t = r.t
        if isinstance(t, tuple) and t[0] == "array" and name == "len":
            u = "u64" if long_(t) else "u32"
            return Ref(Slot(u, ("c", u, t[2])), u)
        if name == "len" and (loan(t) or listed(t)):
            if isinstance(r, Name):                         # no list changes its length here, so this is no place that something could meet
                return Ref(self.var(Name("u32", f"{r.c}.len", "let", r.root, r.way), fixed=True), "u32")
            x = self.inside(r)
            if not isinstance(x, tuple):
                raise Beyond("a list that a turn has made")
            return Ref(Slot("u32", ("lazy", x[1], (*x[2], ("", "len")), "u32")), "u32")
        if not (isinstance(t, tuple) and t[0] == "struct") or self.g.story(t):
            raise Beyond(f".{name}")
        x = dict(self.g.fields(t))[name]
        if isinstance(r, Name):
            return r.step(x, f"{r.c}.{cid(name)}", name)
        return Ref(r.slot, x, (*r.way, name))

    def element(self, r, e, at):
        _, i = self.expr(e, "u32")
        i = self.at_hand(i)
        if not isinstance(r, Name):
            if not (isinstance(r.t, tuple) and r.t[0] == "array") or i[0] != "c" or i[2] >= r.t[2]:
                raise Beyond("it looks for an element of something that a turn made")
            return Ref(r.slot, r.t[1], (*r.way, i[2]))
        if not (isinstance(r.t, tuple) and r.t[0] in ("array", "loan", "list")):
            raise Beyond("a part of a vector")
        size = self.g.takes(r.t[1])
        if size >> 20 or i[0] == "i" and self.g.far_apart(r.t) and abs(i[1]) * size >> 30:      # see HALVES in rt.h. Each other place has a pointer of its own, of which C knows nothing
            raise Beyond("two elements that it uses are a gigabyte apart, or may be, and C doesn't see where such an element is")
        base, n = self.b.elements(r, at, False)
        if "ix(" in base:
            raise Beyond("it looks for the array itself in each turn")
        if i[0] == "c" and r.t[0] == "array" and i[2] < r.t[2]:
            return r.step(r.t[1], f"{base}[{i[2]}]", i[2])
        c = self.fixed(i)
        if c:                                               # the same one in each turn, so that it is there has to be known before
            self.stays((None, i))
            self.settled(f"{c} < {n}")
            return r.step(r.t[1], f"{base}[{c}]", ("in", None) if listed(r.t) else None)
        if i[0] != "i":
            raise Beyond("it uses an element that has another number than the turn")
        self.few |= r.t[0] == "array" and r.t[2] < 2 * SMALL
        if i[2:]:                                           # so far behind the first one the array begins, for this loop
            far = self.fixed(i[2])
            base, n = f"((u8 *)((u64){base} + (u64){far} * sizeof *{base}))", f"((i64){n} - (i64){far})"
        self.settled()                                      # all turns of a block are inside
        key = r.root, r.way, base, i[1]
        if key not in self.cells:
            self.cells[key] = Cell(r.t[1], r, base, n, i[1], len(self.cells))
        return Ref(self.cells[key], r.t[1])

    def of(self, x):
        return list(self.vars.values())[x[1]]

    def var(self, p, fixed=False):
        """A variable from outside, or a part of a record there."""
        if "ix(" in p.c:
            raise Beyond("it looks for a place in each turn")
        key = p.root, p.way, p.c
        if key not in self.vars:
            self.vars[key] = Var(len(self.vars), p.t, p, fixed)
        return self.vars[key]

    def inside(self, r):
        """What is in a slot, or in a part of it."""
        if isinstance(r.slot, Var):
            if r.slot.adds:
                raise Again((r.slot.p.root, r.slot.p.way, r.slot.p.c))
            r.slot.seen = True
        x, t = r.slot.value, r.slot.t
        for k in r.way:
            if isinstance(x, dict):
                x = x[k]
            else:
                x = "lazy", x[1], (*x[2], k), dict(self.parts(t))[k]
            t = dict(self.parts(t))[k]
        return x

    def read(self, r):
        """The value of a place."""
        if isinstance(r, Ref):
            return self.inside(r)
        if self.flat(r.t):
            return self.inside(Ref(self.var(r), r.t))
        if not isinstance(r.t, tuple) or r.t[0] not in ("struct", "array"):
            raise Beyond("a value that is no word and no small record")
        return {k: self.read(r.step(x, inside(r, k), k)) for k, x in self.parts(r.t)}

    def write(self, r, x):
        """This place gets a value, if the turn gets here at all."""
        c = self.live()
        if isinstance(r, Name):
            if not self.flat(r.t):
                x = self.opened(r.t, x)
                for k, u in self.parts(r.t):
                    self.write(r.step(u, inside(r, k), k), x[k])
                return
            r = Ref(self.var(r), r.t)
        old = self.inside(r)

        def put(t, all_, way):
            if not way:
                return self.merge(t, c, x, all_)
            all_ = self.opened(t, all_)
            return {**all_, way[0]: put(dict(self.parts(t))[way[0]], all_[way[0]], way[1:])}
        r.slot.value = put(r.slot.t, r.slot.value, r.way) if r.way else self.merge(r.t, c, x, old)

    # Expressions. Each gives its type and its value. Types are found as body.py finds them, which has said already that the program is right.
    def expr(self, e, want=None):
        n = self.const(e)
        own = None if n is None else self.g.says(e, self.here)
        if own:
            want = own
        elif own is not None:
            n = None
        if real(want) and n is not None:
            if e[0] not in ("un", "bin"):
                return want, ("c", want, repr(float(n)) + "f" * (want == "f32"))
        elif n is not None:
            t = want if word(want) and self.b.fits(n, want) else "u32" if 0 <= n < 1 << 32 else "u64" if n >= 0 else "i64"
            return t, ("c", t, n)
        return getattr(self, "e_" + e[0], self.other)(e, want)

    def other(self, e, want=None):
        raise Beyond(f"`{e[0]}` in an expression")

    def value(self, e, want):
        t, x = self.expr(e, want)
        return self.fit(t, x, want)

    def fit(self, t, x, want):
        if t == want:
            return x
        if not holds(want, t):
            raise Beyond("two types that do not go together")
        return self.wider(want, t, x)

    def wider(self, to, t, x):
        """A number as one of a type that has them all. A sum looks through this to see how large it can be."""
        x = self.at_hand(x)
        if x[0] == "c":
            return "c", to, f"({to}){x[2]}" if real(t) else repr(float(x[2])) + "f" * (to == "f32") if real(to) else x[2]
        if x[0] == "i" and to[0] == "u":
            return x
        if real(to) or t[0] == "i":
            return self.op(to, f"({to}){self.b.unrelated(t, '$0') if real(to) else '$0'}", self.plain(t, x))      # C asks the word if a float is compared that comes from one
        x = self.plain(t, x)
        return self.tmp(to, ("wide", BITS.get(t, 1), x, t), ("wide", to, x, t))

    def plain(self, t, x):
        """The number of a turn as a word."""
        return self.op(t, (f"$0{x[1]:+d}" if x[1] else "$0") + "+$1" * len(x[2:]), ("turn",), *x[2:]) if x[0] == "i" else x

    def still(self, x):
        """Is this the same in each turn? To ask once all steps are there."""
        if x not in self.stills:
            d = self.how(x)
            self.stills[x] = x[0] == "c" or x[0] == "v" and x[1] not in self.changed or d[0] in ("op", "pick", "wide") and ("turn",) not in d and all(map(self.still, terms(d)))
        return self.stills[x]

    def fixed(self, x):
        """The same while the steps are made, and how C works it out before the first turn. None if it isn't, or if that is long."""
        if x[0] == "c":
            return self.literal(x)
        if x[0] == "v":
            p = self.of(x).p
            return None if ("moves", p.root, p.way, p.c) in self.carried or self.of(x).value != x else p.c
        if x[0] != "t":
            return None
        d, t, parts = self.how(x), self.tmps[x[1]], []
        if d[0] not in ("op", "wide", "pick") or not d[3:] or ("turn",) in d:
            return None
        for y in d[3:5] if d[0] == "op" else d[2:3] if d[0] == "wide" else d[1:4]:
            parts.append(self.fixed(y) if y else "")
            if parts[-1] is None:                           # and nobody looks further, or it would take forever where each step uses the one before twice
                return None
        out = re.sub(r"\$([01])", lambda m: parts[int(m[1])], d[2]).replace("`", " ") if d[0] == "op" else parts[0] if d[0] == "wide" else f"{parts[0]} ? {parts[1]} : {parts[2]}"
        return f"(({t})({out}))" if len(out) < 400 else None

    def stays(self, x):
        """What this is worked out from may not change in the loop. That is seen at the end."""
        for y in terms(x):
            if y[0] == "v":
                self.of(y).fixed = self.of(y).fixed or "asked"
            else:
                self.stays(self.how(y))

    def away(self, n, far, more):
        """So far away from the turn, in a word of `n` bits. The guards before the first turn say that it fits."""
        if far >= 1 << n:
            raise Beyond("a number that fits in no turn")
        self.settled()
        self.low = max(self.low, -far)
        for x in more:
            c = self.fixed(x)
            if not c:
                raise Beyond("it takes too much to say where it looks")
            self.stays(x)
            self.settled(f"(u64){c} + {max(far, 0)} + (u64){{last}} <= {1 << n}ull" if n < 64 else f"{c} <= {FAR}ull && {{last}} <= {FAR}ull")
        if not more:
            self.high[n] = max(self.high.get(n, 0), far)
        return "i", far, *more

    def alike(self, t, x, t2, y):
        if t == t2:
            return t, x, y
        return (t, x, self.wider(t, t2, y)) if holds(t, t2) else (t2, self.fit(t, x, t2), y)

    def odd_one(self, e):
        return e[0] == "name" and e[2] in ("inf", "nan") and (e[2] not in self.g.decls or ours(self.g, e[1])) and not self.here(e[2])

    def pair(self, a, b, want=None):
        t, x = self.expr(a, want)
        t2, y = self.expr(b, given(t))
        return (t, x), (t2, y)

    def e_real(self, e, want):
        t = want if real(want) else "f64"
        return t, ("c", t, e[2] + "f" * (t == "f32"))

    def e_bool(self, e, want):
        return "bool", YES if e[2] else NO

    def e_name(self, e, want):
        if self.odd_one(e):
            t = want if real(want) else "f64"
            return t, ("c", t, f"{e[2].upper()}_{t}")
        r = self.ref(e)
        return r.t, self.read(r)

    e_at = e_name

    def e_dot(self, e, want):
        return self.make_case(e[2][2], e[3], []) if self.is_case(e) else self.e_name(e, want)

    def make_case(self, enum, case, args):
        t = self.g.type(enum)
        if not self.g.flat(t) or args:
            raise Beyond("a case with parts")
        return t, ("c", t, [k for k, _ in self.g.cases(t)].index(case))

    def e_list(self, e, want):
        inner = want[1] if isinstance(want, tuple) and want[0] in ("array", "loan") else None
        if listed(want) or not e[2] or len(e[2]) > 16:
            raise Beyond("a list that a turn makes")
        t, x = self.expr(e[2][0], inner)                     # once: a list in a list in a list would take for ever
        inner = inner or t
        return ("array", inner, len(e[2])), {0: self.fit(t, x, inner), **{k: self.value(y, inner) for k, y in enumerate(e[2][1:], 1)}}

    def led(self, e, what):
        """What this leads to if it is for many types, or goes by the type of a value. Only body.py fills those in: see generic.py."""
        from lower import Seen
        got = led(self.g, Seen.of(self.g, self.where), e) if self.where[0] in ("fn", "pub") else None
        if not got:
            raise Beyond(what)
        return got

    def e_make(self, e, want):
        if not isinstance(e[2], str) or self.g.decls.get(e[2], [""])[0][:3] == "any":
            e = *e[:2], self.led(e, "something for many types")[0], *e[3:]
        if self.g.decls.get(e[2], [""])[0] in ("fn", "pub", "extern"):
            return self.call(e[2], [("label", x[1], n, x) for n, x in e[3]])
        t = self.g.type(e[2], e[1])
        if not e[3]:
            return t, self.zero(t)
        given, fields = dict(e[3]), dict(self.parts(t))
        if set(given) != set(fields):
            raise Beyond("a record with a list")
        return t, {**{n: None for n in fields}, **{n: self.value(x, fields[n]) for n, x in e[3]}}

    def e_un(self, e, want):
        _, at, op, x = e
        if op == "!":
            return "bool", self.flip(self.at_hand(self.value(x, "bool")))
        t, x = self.expr(x, want)
        if real(t):
            return t, self.op(t, "-$0", x)
        if not word(t):
            raise Beyond("a vector")
        return t, self.op(t, f"({t})~$0", self.plain(t, self.at_hand(x))) if op == "~" else self.checked("-", t, ("c", t, 0), x)

    def e_bin(self, e, want):
        _, at, op, a, b = e
        if op in ("&&", "||"):
            x = self.at_hand(self.value(a, "bool"))
            y = self.at_hand(self.under(x if op == "&&" else self.flip(x), lambda: self.value(b, "bool")))
            return "bool", self.both(x, y) if op == "&&" else self.either(x, y)
        ask = None if op in ("==", "!=", "<", ">", "<=", ">=") else want if number(want) else None
        if op in ("<<", ">>", "<<%"):
            t, x = self.expr(a, want)
            if not word(t):
                raise Beyond("a vector")
            return t, self.checked(op, t, x, self.value(b, "u32"))
        (t, x), (t2, y) = self.two(a, b, ask)
        if vec(t) or vec(t2):
            raise Beyond("a vector")
        if op in ("==", "!="):
            c = self.equal(t, x, t2, y)
            return "bool", self.flip(c) if op == "!=" else c
        t, x, y = self.alike(t, x, t2, y)
        if op in ("<", ">", "<=", ">="):
            return "bool", self.compare(op, t, x, y)
        return t, self.checked(op, t, x, y)

    def compare(self, op, t, x, y):
        x, y = self.at_hand(x), self.at_hand(y)
        if x[0] == y[0] == "c" and not real(t):
            return YES if {"<": x[2] < y[2], ">": x[2] > y[2], "<=": x[2] <= y[2], ">=": x[2] >= y[2], "==": x[2] == y[2]}[op] else NO
        d = self.how(x)
        if d[0] == "pick" and d[2][0] == d[3][0] == y[0] == "c" and not real(t):      # which of two it is: then ask that
            return self.choice("bool", d[1], self.compare(op, t, d[2], y), self.compare(op, t, d[3], y))
        two = [self.literal(z) if z[0] == "c" else self.b.unrelated(t, f"${k}") for k, z in enumerate((x, y))]
        return self.op("bool", ordered(op, *two).replace(" ", "") if real(t) and op != "==" else op.join(two), self.plain(t, x), self.plain(t, y))

    def equal(self, t, x, t2, y, how="eq"):
        for u, p, v, q in ((t, x, t2, y), (t2, y, t, x)):
            if isinstance(u, tuple) and u[0] == "or" and u != v:
                p = self.opened(u, p)
                fine = self.compare("==", "u32", p["why"], ("c", "u32", 0))
                return self.compare("==", "u32", p["why"], self.wrapped("+", "u32", q, ("c", "u32", 1))) if v == u[2] else self.both(fine, self.at_hand(self.equal(u[1], p["x"], v, q, how)))
        if self.flat(t):
            t, x, y = self.alike(t, x, t2, y)
            if how == "alike" and real(t):
                return self.op("bool", f"{self.b.unrelated(None, f'bits_{t}($0)')}=={self.b.unrelated(None, f'bits_{t}($1)')}", x, y)
            return self.compare("==", t, x, y)
        if t != t2 or t[0] not in ("struct", "array"):
            raise Beyond("it compares more than words and small records")
        c, x, y = YES, self.opened(t, x), self.opened(t, y)
        for k, u in self.parts(t):
            c = self.both(c, self.at_hand(self.equal(u, x[k], u, y[k], how)))
        return c

    def wrapped(self, op, t, x, y, at=None):
        """What does not fit is dropped."""
        x, y = self.plain(t, self.at_hand(x)), self.plain("u32" if op == "<<%" else t, self.at_hand(y))
        if op == "<<%":
            return self.op(t, f"wrap_{t}($0,$1)", x, y)
        n = BITS[t]
        if x[0] == y[0] == "c":
            v = {"+": x[2] + y[2], "-": x[2] - y[2], "*": x[2] * y[2], "&": x[2] & y[2], "|": x[2] | y[2], "^": x[2] ^ y[2]}[op[0]] & (1 << n) - 1
            return "c", t, v - (1 << n) * (t[0] == "i" and v >> n - 1)
        wide = "u64" if n == 64 else "u32"
        r = self.op(t, f"({t})(({wide})$0{op[0]}({wide})$1)", x, y)
        if op == "&" and "c" in (x[0], y[0]):
            self.masks[r] = (x if x[0] == "c" else y)[2]
        return r

    def checked(self, op, t, x, y):
        """What an operator gives for two values of one type. If the author's one would stop, so does the loop."""
        x, y = self.at_hand(x), self.at_hand(y)
        if real(t):
            if op not in ("+", "-", "*", "/", "%"):
                raise Beyond(op)
            return self.op(t, f"rem_{t}($0,$1)" if op == "%" else f"$0{op}$1", x, y)
        if op not in ("+", "-", "*", "/", "%", "<<", ">>"):
            return self.wrapped(op, t, x, y)
        n, S = BITS[t], t[0] == "i"
        if x[0] == y[0] == "c":
            none = op in ("/", "%") and not y[2] or op in ("<<", ">>") and y[2] >= n or op == "%" and y[2] == -1 and x[2] == -(1 << n - 1)
            v = None if none else self.g.const(("bin", 0, op, ("num", 0, x[2]), ("num", 0, y[2])))
            if v is None or not self.b.fits(v, t):
                self.need(YES, n)
                return "c", t, 0
            return "c", t, v
        if op == "+" and y[0] == "i":
            x, y = y, x
        if op in "+-" and x[0] == "i" and y[0] == "c" and abs(far := x[1] + (y[2] if op == "+" else -y[2])) < 1 << 31:
            if far < 0 and x[2:]:                           # then it is the other number that has to be so large, as the first turn may well be 0
                self.settled(f"{self.fixed(x[2])} >= {-far}")
                return self.away(n, 0, (self.op(t, f"({t})($0{far:+d})", x[2]),))
            return self.away(n, far, x[2:])
        if op == "+" and x[0] == "i" and not x[2:] and self.fixed(y):
            return self.away(n, x[1], (y,))
        u, zero = "u64" if n == 64 else "u32", ("c", t, 0)
        x, y = self.plain(t, x), self.plain("u32" if op in ("<<", ">>") else t, y)
        if op in "+-*" and self.fits(op, t, x, y):          # C sees that as well, but not always, and a product of 128 bits is slow
            return self.wrapped(op, t, x, y)
        if op in "+-":
            r = self.wrapped(op, t, x, y)
            if not S:
                self.need(self.compare("<", t, r, x) if op == "+" else self.compare("<", t, x, y), n)
            else:                                           # the sign of the result is wrong for these two
                self.need(self.op("bool", "($0&$1)<0", self.op(t, "$0^$1", x, r), self.op(t, "$0^$1", *((y, r) if op == "+" else (x, y)))), n)
            return r
        if op == "*":                                       # its upper half says if it fits. Asked for a truth, Clang takes an instruction that has no vectors
            wide, r = f"{t[0]}{max(32, 2 * n)}", self.wrapped(op, t, x, y)
            if n == 64:
                high = self.op("u64", f"(u64)(({'' if S else 'unsigned`'}__int128)$0*$1>>64)", x, y)
            else:
                high = self.op(f"u{n}", f"(u{n})($0>>{n})", self.op(wide, f"({wide})$0*({wide})$1", x, y))
            self.need(self.op(f"u{n}", f"$0^(u{n})($1>>{n - 1})", high, r) if S else high, n, f"u{n}")
            return r
        if op in "/%":
            bad = self.compare("==", t, y, zero)
            if S and (y[0] != "c" or y[2] == -1):
                bad = self.either(bad, self.both(self.compare("==", t, y, ("c", t, -1)), self.compare("==", t, x, ("c", t, -(1 << n - 1)))))
            self.need(bad, n)
            return self.op(t, f"({t})($0{op}$1)", x, y if bad == NO else self.choice(t, bad, ("c", t, 1), y))
        if y[0] == "c" and y[2] < n:
            r = self.op(t, f"({t})(({u})$0<<{y[2]})" if op == "<<" else f"({t})($0>>{y[2]})", x)
            back = f"({t})($0>>{y[2]})!=$1"
        else:
            self.need(self.compare(">=", "u32", y, ("c", "u32", n)), n)
            y = self.op("u32", f"$0&{n - 1}", y)
            r = self.op(t, f"({t})(({u})$0<<$1)" if op == "<<" else f"({t})($0>>$1)", x, y)
            back = None
        if op == "<<":
            self.need(self.op("bool", back, r, x) if back else self.op("bool", "$0!=$1", self.op(t, f"({t})($0>>$1)", r, y), x), n)
        return r

    def e_pick(self, e, want):
        _, at, cond, a, b = e
        c, sides = self.at_hand(self.value(cond, "bool")), {}
        for k, x in self.two_sides(a, b):
            sides[k] = self.under(self.flip(c) if k else c, lambda: self.expr(x, want))
            want = self.from_side(a if k else b, x, sides[k][0]) or want or sides[k][0]
        (t, x), (t2, y) = sides[0], sides[1]
        if loan(t) or listed(t):
            raise Beyond("one of two pieces")
        t, x, y = self.alike(t, x, t2, y)
        if self.flat(t):
            x, y = self.plain(t, self.at_hand(x)), self.plain(t, self.at_hand(y))
        return t, self.merge(t, c, x, y)

    def e_try(self, e, want):
        t, x = self.expr(e[2])
        if not (isinstance(t, tuple) and t[0] == "or"):
            raise Beyond("`try`")
        x = self.opened(t, x)
        bad = self.flip(self.compare("==", "u32", x["why"], ("c", "u32", 0)))
        self.under(bad, lambda: self.leave() if self.fn is None else self.back({**self.zero(self.fn.gives), "why": x["why"]}))
        return t[1], x.get("x")

    # Calls. A function without a loop is followed into.
    def e_call(self, e, want):
        _, at, f, args = e
        g = self.g
        if f[0] == "dot" and self.is_case(f):
            return self.make_case(f[2][2], f[3], args)
        if f[0] == "dot":
            return self.call(*self.led(e, "a call of something that belongs to a value"))
        if f[0] != "name":
            raise Beyond("a call of what something gives")
        name = f[2]
        if name[0] == "$":                                  # the compiler wrote this
            name = name[1:]
        elif unsure(g, name, at):
            raise Beyond(f"a call of {name} in the library")
        elif name in g.decls:
            if g.decls[name][0] == "anyfn":
                return self.call(*self.led(e, f"a call of {name}, which is for many types"))
            if not args and g.decls[name][0] == "struct":
                return self.e_make(("make", at, name, []), want)
            if g.decls[name][0] == "anystruct":             # `Pair()`, whose types are those that are wanted here
                raise Beyond("something for many types")
            return self.call(name, args)
        if number(name):
            t, x = self.expr(args[0], name if real(name) else None)
            return name, self.cast(name, t, x)
        if name in ("min", "max"):
            a, b = args[::-1] if self.loose(args[0]) else args
            (t, x), (t2, y) = self.two(a, b, want)
            t, x, y = self.alike(t, x, t2, y)
            return t, self.op(t, f"{name}_{t}($0,$1)", self.plain(t, self.at_hand(x)), self.plain(t, self.at_hand(y)))
        if name == "rotl":
            t, x = self.expr(args[0], want)
            return t, self.op(t, f"rotl_{t}($0,$1)", self.plain(t, self.at_hand(x)), self.plain("u32", self.at_hand(self.value(args[1], "u32"))))
        if name == "copy" and not g.owns(self.what_type(args[0])):      # what is for many types has to say it
            return self.expr(args[0], want)
        if name == "fine":
            t, x = self.expr(args[0])
            return "bool", self.compare("==", "u32", self.opened(t, x)["why"], ("c", "u32", 0))
        if name == "alike":
            a, b = args[::-1] if self.loose(args[0]) else args
            (t, x), (t2, y) = self.two(a, b)
            return "bool", self.equal(t, x, t2, y, "alike")
        if name in MATH and MATH[name] < 3:
            return self.math(name, args, want)
        if name in WORDS and name in ("ones", "leading", "trailing", "reverse_bits", "reverse_bytes", "high"):
            (t, x), (t2, y) = self.pair(*args) if len(args) == 2 else (self.expr(args[0]), (None, None))
            t, x, y = self.alike(t, x, t2, y) if t2 else (t, x, None)
            if not (word(t) and t[0] == "u"):
                raise Beyond("a vector")
            what = f"{name}_{t}"
            g.helpers.setdefault(what, word_text(g, name, t))
            some = [self.plain(t, self.at_hand(z)) for z in (x, y) if z is not None]
            got = "u32" if name in ("ones", "leading", "trailing") else t
            return got, self.op(got, f"{what}({'$0,$1' if len(some) == 2 else '$0'})", *some)
        raise Beyond(f"a call of {name}")

    def what_type(self, e):
        """Once for each place, or calls inside of calls would take for ever. And nothing of it stays: who asks may stand before a choice, and then a check in here would count for all turns."""
        if id(e) not in self.typed:
            with only_looks([self, *([self.fn] if self.fn else [])], ("typed",)):      # a `try` ends the function that is being followed
                self.typed[id(e)] = e, self.expr(e)[0]
        return self.typed[id(e)][1]

    def math(self, name, args, want):
        some = want if real(want) else "f64"
        if name in ("rounded", "of_bits"):
            t, x = self.expr(args[0], None if name == "rounded" else "u32" if some == "f32" else "u64")
            x = self.plain(t, self.at_hand(x))
            return (some, self.op(some, f"({some}){self.b.unrelated(t, '$0')}", x)) if name == "rounded" else ("f" + t[1:], self.op("f" + t[1:], f"of_bits_{t}($0)", x))
        t = next((self.what_type(x) for x in args if not self.untyped(x)), some)
        if name == "abs" and word(t) and t[0] == "i":       # the larger of x and -x, and there is no -x for the lowest number
            x = self.value(args[0], t)
            return t, self.op(t, f"max_{t}($0,$1)", self.plain(t, self.at_hand(x)), self.plain(t, self.at_hand(self.checked("-", t, ("c", t, 0), x))))
        if not real(t):
            raise Beyond(f"{name} of something that is no float")
        to, one = gives(name, t), "each_whole" if name == "whole" else name      # what one instruction does for one number Clang can't do for many
        return to, self.op(to, f"{one}_{t}({'$0,$1' if len(args) == 2 else '$0'})", *[self.value(x, t) for x in args])

    def cast(self, to, t, x):
        """A number as another one. The loop is left if there is none that is equal."""
        if self.g.flat(t):
            return self.cast(to, "u32", self.op("u32", f"{self.g.helper('number', t)}(({self.g.c(t)})$0)", x))
        if not number(t) and t != "bool":
            raise Beyond("the number of something that may have failed")
        if t == to:
            return x
        if t == "bool" or holds(to, t) or (to, t) == ("f32", "f64") or real(to) and word(t) and BITS[t] <= (32 if to == "f64" else 16):
            return self.op(to, f"({to})$0", x) if real(to) and t == "f64" else self.wider(to, t, x)
        x = self.at_hand(x)
        if x[0] == "c":
            if real(to) or real(t):
                raise Beyond("a number with a fraction that is known now")
            if not self.b.fits(x[2], to):
                self.need(YES, BITS[t])
            return "c", to, x[2] if self.b.fits(x[2], to) else 0
        x = self.plain(t, x)
        if real(to) or real(t):
            one = f"{'try' if real(to) else 'each'}_{to}_{t}({self.b.unrelated(t, '$0')},&r_)"      # which C can do on vectors
            self.need(self.op("bool", f"({{{to}`r_;!{one};}})", x), 32)
            return self.op(to, f"({{{to}`r_=0;{one};r_;}})", x)
        (a, b), (c, d) = ends(to), self.span(t, x)
        if b < d:
            self.need(self.compare(">", t, x, ("c", t, b)), BITS[t])
        if a > c:
            self.need(self.compare("<", t, x, ("c", t, a)), BITS[t])
        return self.op(to, f"({to})$0", x)

    def call(self, name, args):
        g, d = self.g, self.g.decls[name]
        if d[0] not in ("fn", "pub") or g.waits(d) or g.timed == name or self.deep >= DEEP:
            raise Beyond(f"a call of {name}")
        if name in g.raw:                                   # what ships there isn't what stands here
            raise Beyond(f"{name}, whose instructions nobody has looked at")
        params = g.params(d)
        if len(params) != len(args) or "wrong" in g.function(d):
            raise Beyond(f"a wrong call of {name}")
        if any(x[0] in ("while", "do", "wait", "once") for x in nodes(d[5])):
            raise Beyond(f"it calls {name}, which does more than to work something out")
        env = {}
        for (mode, n, t), a in zip(params, self.b.bare([n for _, n, _ in params], args)):
            if mode != "read" or a[0] in ("edit", "shared"):
                raise Beyond(f"it calls {name}, which may change what it is given")
            if loan(t):
                r = self.ref(a)
                if not isinstance(r, Name):
                    raise Beyond("a piece of what a turn made")
                env[n] = r
            else:
                x = self.value(a, t)
                env[n] = Ref(Slot(t, x), t)
        gives = g.type(d[4], d[1]) if d[4] else None
        was, whose = (self.env, self.path, self.fn, self.done, self.orelse, self.leaving), self.where
        self.where = d
        self.env, self.path, self.done, self.orelse, self.deep = env, self.live(), [NO], None, self.deep + 1
        self.fn = Function(gives, self.zero(gives) if gives and gives[:2] == ("or", None) else None)
        try:
            self.block(d[5])
            ret = self.fn.ret
            if gives and gives[:2] != ("or", None):
                self.need(self.flip(self.done[0]))          # it would end without a value
            return gives, self.zero(gives) if gives and ret is None else ret     # without a value it never gets to its end
        finally:
            self.env, self.path, self.fn, self.done, self.orelse, self.leaving = was
            self.where = whose
            self.deep -= 1

    def back(self, x):
        """The function that is being followed ends here with this value."""
        c, f = self.live(), self.fn
        if f.gives:
            f.ret = x if f.ret is None else self.merge(f.gives, c, x, f.ret)
        self.done[0] = self.either(self.done[0], c)

    # Statements.
    def block(self, stmts):
        env = dict(self.env)
        for s in stmts:
            if s[0] in FACTS or s[0] in ("note", "pass"):   # a note only looks, and nobody reads it in what ships
                continue
            if self.live() == NO:
                break
            getattr(self, "s_" + s[0], self.s_other)(s)
        self.env = env

    def s_other(self, s):
        raise Beyond({"while": "there is another loop in it", "adds": "all turns add to one thing", "check": "there is an `else` behind a check in it", "instead": "there is an `else` behind a check in it"}.get(s[0], f"there is a `{s[0]}` in it"))

    def s_let(self, s):
        word_, at, name, t, e, other = s
        t = self.g.type(t, at, self.here) if t else None
        if e is None:
            if name != "_":
                self.env[name] = Ref(Slot(t, self.zero(t)), t)
            return
        if e[0] == "name" and e[2] == "unset" and not self.here("unset"):
            raise Beyond("something that is unset")
        if other is not None:
            self.orelse = NO
        have, x = self.expr(e, t)
        if other is not None:
            if isinstance(have, tuple) and have[0] == "or" and t != have:
                x = self.opened(have, x)
                bad = self.flip(self.compare("==", "u32", x["why"], ("c", "u32", 0)))
                self.orelse, have, x = self.either(self.orelse, self.both(self.live(), bad)), have[1], x.get("x")
        if t and have is not None:
            x = self.value(e, t) if self.free(e) else self.fit(have, x, t)
        if other is not None:
            bad, self.orelse = self.orelse, None
            self.under(bad, lambda: self.side(other))
        if have is None:
            if other is None or name != "_":
                raise Beyond("a value that is nothing")
            return
        t = t or have
        if loan(t) or listed(t) or self.g.owns(t):
            raise Beyond("a list that a turn makes")
        if name != "_":
            self.env[name] = Ref(Slot(t, x), t)

    s_var = s_let

    def s_place(self, s):
        self.env[s[3]] = self.ref(s[4])

    def s_do(self, s):
        if s[2][0] not in ("call", "try"):
            raise Beyond("it does something")
        self.expr(s[2])

    def s_set(self, s):
        _, at, left, op, e = s
        r = self.ref(left)
        t = r.t
        if loan(t) or listed(t) or self.g.owns(t):
            raise Beyond("it changes a list or a piece")
        shift = op in ("<<=", ">>=", "<<%=")
        if op == "=" and e[0] == "bin" and e[2] == "+" and left[0] == "name" and word(t):
            sides = [x for x in e[3:5] if not (x[0] == "name" and x[2] == left[2])]
            if len(sides) == 1:                             # `n = n + x` is `n += x`
                op, e = "+=", sides[0]
        if op == "=":
            x = self.value(e, t)
            return self.write(r, self.plain(t, self.at_hand(x)) if self.flat(t) else x)
        v = self.value(e, "u32" if shift else t)
        if (op == "+=" and word(t) or op == "-=" and t in ("i32", "i64")) and t not in ("i8", "i16") and isinstance(r, Name):
            x = self.var(r)
            if (x.p.root, x.p.way, x.p.c) not in self.carried and not x.seen and x.value == ("v", x.n):
                v = self.plain(t, self.at_hand(v))
                x.adds.append((op[0], self.choice(t, self.live(), v, ("c", t, 0))))
                self.flags = True
                return
        self.write(r, self.checked(op[:-1], t, self.read(r), v))

    def side(self, stmts):
        """One way on after a condition. If that leaves the loop, all that it does is for the loop as it was written."""
        if self.fn is None and len(self.done) == 1 and leaves(stmts) and not any(n[0] == "continue" for n in nodes(stmts)):
            return self.leave() if self.live() != NO else None
        self.block(stmts)

    def s_if(self, s):
        c = self.at_hand(self.value(self.b.guessed(s[2])[0], "bool"))
        self.under(c, lambda: self.side(s[3]))
        self.under(self.flip(c), lambda: self.side(s[4]))

    def s_match(self, s):
        _, at, e, arms = s
        t, x = self.expr(e)
        either = isinstance(t, tuple) and t[0] == "or"
        if either:
            x = self.opened(t, x)
        elif not word(t) and not self.g.flat(t):
            raise Beyond("a `match` on something with parts")
        cases = None if word(t) or either else [k for k, _ in self.g.cases(t)]
        rest = YES
        for items, body in arms:
            c, names = NO, []
            for item in items:
                if item[0] == "case" and item[2] == "_":
                    c = rest
                elif either:
                    failed = self.flip(self.compare("==", "u32", x["why"], ("c", "u32", 0)))
                    c = self.either(c, failed if item[2] == "Failed" else self.flip(failed))
                    got = (t[2], self.wrapped("-", "u32", x["why"], ("c", "u32", 1))) if item[2] == "Failed" else (t[1], x.get("x"))
                    names = [(n, *got) for n in item[3] if n != "_"]
                else:
                    lo, hi = [cases.index(item[2])] * 2 if cases else self.b.numbers_of(item, t, self.const)
                    c = self.either(c, self.compare("==", t, x, ("c", t, lo)) if lo == hi else self.both(self.compare("<=", t, ("c", t, lo), x), self.compare("<=", t, x, ("c", t, hi))))
            env = dict(self.env)
            for n, u, v in names:
                self.env[n] = Ref(Slot(u, v), u)
            self.under(c, lambda: self.side(body))
            self.env, rest = env, self.both(rest, self.flip(c))

    def s_for(self, s):
        _, at, name, lo, hi, body = s
        a, b = self.const(lo), self.const(hi)
        if a is None or b is None or b - a > 8:
            raise Beyond("there is another loop in it")
        (t, x), (t2, y) = self.pair(lo, hi)
        t, _, _ = self.alike(t, x, t2, y)
        env = dict(self.env)
        self.done.append(NO)                                # after a `break`, and after a `continue`
        for k in range(a, b):
            self.done.append(NO)
            self.env[name] = Ref(Slot(t, ("c", t, k)), t)
            self.block(body)
            self.done.pop()
        self.done.pop()
        self.env = env

    def s_break(self, s):
        if len(self.done) < 3:
            return self.leave()
        self.done[-2] = self.either(self.done[-2], self.live())

    def s_continue(self, s):
        self.done[-1] = self.either(self.done[-1], self.live())

    def s_return(self, s):
        if self.fn is None:
            return self.leave()
        e, gives = s[2], self.fn.gives
        either = isinstance(gives, tuple) and gives[0] == "or"
        if e is None:
            return self.back(self.zero(gives) if gives else None)
        if not either:
            x = self.value(e, gives)
            return self.back(self.plain(gives, self.at_hand(x)) if self.flat(gives) else x)
        t, x = self.expr(e, gives[1])
        if t == gives:
            return self.back(x)
        if t == gives[2]:
            return self.back({**self.zero(gives), "why": self.wrapped("+", "u32", x, ("c", "u32", 1))})
        x = self.value(e, gives[1]) if self.free(e) else self.fit(t, x, gives[1])
        self.back({"why": ("c", "u32", 0), "x": self.plain(gives[1], self.at_hand(x)) if self.flat(gives[1]) else x})

    def s_assert(self, s):
        if s[2][0] == "every":
            raise Beyond("it asks something of every element")
        self.need(self.flip(self.at_hand(self.value(s[2], "bool"))))

    # The end of the turn: what it leaves behind.
    def ends(self):
        new = {v.n: (v.t, self.plain(v.t, self.at_hand(v.value))) for v in self.vars.values() if v.value != ("v", v.n)}
        self.large = SMALL if any((self.g.size(c.t) or 8 * self.whole_lot(c.t)) > 4 for c in self.cells.values()) else LARGE       # large elements in a large block are slow
        self.sums = {v.n: self.sum(v) for v in self.vars.values() if v.adds}
        for c in list(self.cells.values()):
            self.store(c)
        for n, (_, x) in new.items():                       # after all that needs what they were. If one is made of another one that changes, `folds` takes no such turn
            self.step("set", n, x)
        self.changed = {a[0] for kind, *a in self.steps if kind in ("set", "add")}
        used = {(a[1], a[2]) if kind == "load" else (a[0], a[1]) for kind, *a in self.steps if kind in ("load", "store")}
        for c in list(self.cells.values()):                 # nobody needs what is there, but it still has to be there
            if not any((p, c.off) in used for (key, _), (p, *_) in self.pieces.items() if key == c.key):
                self.touch(c)
        first = next((k for k, s in enumerate(self.steps) if s[0] == "store"), len(self.steps))
        self.steps[first:] = sorted(self.steps[first:], key=lambda s: s[0] != "load")      # each load means what was there before the turn, so none may come after a store
        self.apart()

    def touch(self, c):
        t, way = c.t, ()
        while not self.flat(t):
            if listed(t):
                return self.load(c, (*way, ("", "len")), "u32")
            k, t = self.parts(t)[0]
            way = *way, k
        self.at_hand(("lazy", list(self.cells.values()).index(c), way, t))

    def sum(self, v):
        """The parts of the blocks are as narrow as they can be: how many bits that takes for a block of the largest size."""
        w, room = BITS[v.t], lambda got: next((b for b in (8, 16, 32, 64) if self.large * sum(m for _, m in got) < 1 << b), None)
        got = v.t[0] == "u" and [self.bounded(v.t, x) for _, x in v.adds]
        bits = got and room(got)
        if not bits:                                        # they may be so large that a part has no room for them, or below zero
            got, w = self.shifted(v), 64
            bits = room(got)
        for e, m in got:
            if m:
                self.step("add", v.n, w, bits, e)
        return bits

    def shifted(self, v):
        """A sum of numbers that may be below zero, or that have all 64 bits. What is added up is how far each is from the least that it may be, in a sum of its own that
        begins at 0. `called` adds that to the variable, and takes all the least ones away again. It starts only if the variable is so small, and
        does only so many turns, that no sum on the way can be one that doesn't fit."""
        least, most, got = 0, 0, []
        for sign, x in v.adds:
            lo, hi = self.span(v.t, x)
            if hi - lo > 1 << 41:                           # who knows. But numbers are seldom large, and if one is, the loop goes on as it was written
                lo, hi = -(1 << 40) * (v.t[0] == "i"), (1 << 40) - 1
                self.flags = True                           # whatever else the turn did since. A turn that adds nothing adds 0
                self.step("stop", 64, self.op("bool", f"(u64)$0-(u64)({lo}ll)>{hi - lo}ull", x))
            got.append((self.over(x, sign, lo, hi), (1 << (hi - lo).bit_length()) - 1))
            least, most = least + (lo if sign == "+" else -hi), most + max(abs(lo), abs(hi), hi - lo)
        if most > 1 << (17 if v.t == "i32" else 48):        # then it would be for few turns
            raise Again((v.p.root, v.p.way, v.p.c))
        v.shift, v.most = least, most
        return got

    def span(self, t, x):
        """Between which numbers this is, as far as one sees that here."""
        if x[0] == "c":
            return x[2], x[2]
        if x[0] != "t":
            return ends(t)
        if x not in self.spans:
            self.spans[x] = self.look(t, self.how(x))
        return self.spans[x]

    def look(self, t, d):
        if d[0] == "pick":
            (a, b), (c, e) = self.span(t, d[2]), self.span(t, d[3])
            return min(a, c), max(b, e)
        if d[0] != "op":
            return ends(t)
        to = re.fullmatch(r"\((\w+)\)\$0", d[2])
        if to and to[1] in BITS and d[3][0] == "t" and self.tmps[d[3][1]] in BITS:
            got = self.span(self.tmps[d[3][1]], d[3])
            return got if all(ends(x)[0] <= got[0] and got[1] <= ends(x)[1] for x in (t, to[1])) else ends(t)
        n = r"(\$[01]|\(\(\w+\)-?\d+u?ll\))"             # a constant is in the text itself
        way = re.fullmatch(rf"\({t}\)\((\(u(?:32|64)\))?{n}([-+*&%/])(?(1)\(u(?:32|64)\)){n}\)", d[2])
        side = lambda x: self.span(t, d[3 + int(x[1])]) if x[0] == "$" else (int(re.search(r"-?\d+u?ll", x)[0].rstrip("ul")),) * 2
        got = way and self.reach(way[3], side(way[2]), side(way[4]))
        return got if got and ends(t)[0] <= got[0] and got[1] <= ends(t)[1] else ends(t)

    def fits(self, op, t, x, y):
        lo, hi = self.reach(op, self.span(t, x), self.span(t, y))
        return ends(t)[0] <= lo and hi <= ends(t)[1]

    @staticmethod
    def reach(op, x, y):
        """Between which numbers the result is, if there is room for it."""
        (a, b), (c, d) = x, y
        if op in "%/&" and (a < 0 or c < (op != "&")):
            return None
        return {"+": (a + c, b + d), "-": (a - d, b - c), "%": (0, min(b, d - 1)), "/": (0, b // max(1, c)), "&": (0, min(b, d))}.get(op) or (min(a * c, a * d, b * c, b * d), max(a * c, a * d, b * c, b * d))

    def over(self, x, sign, lo, hi, deep=4):
        """How far this is from the least one. Of picks of picks it only writes out a few: each may be asked for twice."""
        bits = (hi - lo).bit_length()
        if x[0] == "c":
            far = x[2] - lo if sign == "+" else hi - x[2]
            return "c", "u64", far if 0 <= far <= hi - lo else 0      # one that is too large never counts, as the block has not happened
        d = self.how(x)
        if d[0] == "pick" and deep:
            return "pick", d[1], self.over(d[2], sign, lo, hi, deep - 1), self.over(d[3], sign, lo, hi, deep - 1), "u64"
        t = next(f"u{n}" for n in (8, 16, 32, 64) if bits <= n)
        return "low", max(1, bits), self.op(t, f"({t})((u64)$0-(u64)({lo}ll))" if sign == "+" else f"({t})((u64)({hi}ll)-(u64)$0)", x)

    def bounded(self, t, x, deep=4):
        """The same term so that one sees how large it can be, and how large that is."""
        w = 1 if t == "bool" else BITS[t]
        if x[0] == "c":
            return x, x[2]
        d = self.how(x)
        if d[0] == "pick" and deep:
            (a, m), (b, n) = self.bounded(t, d[2], deep - 1), self.bounded(t, d[3], deep - 1)
            return ("pick", d[1], a, b, t), max(m, n)
        if d[0] == "wide":
            return self.bounded(d[3], d[2], deep)
        n = self.masks.get(x, -1)
        if n >= 0:
            return ("low", n.bit_length(), x), (1 << n.bit_length()) - 1
        return ("low", w, x), (1 << w) - 1

    def store(self, c):
        first = "lazy", list(self.cells.values()).index(c), (), c.t
        if c.value == first:
            return
        c.written = True
        whole = self.whole(c.t)

        def leaves_(t, x, way):
            if self.flat(t):
                yield t, x, way
            elif whole or x != (*first[:2], way, t):        # what stays as it is needs no store, if it has one of its own
                for k, u in self.parts(t):
                    yield from leaves_(u, self.opened(t, x)[k], (*way, k))
        if whole:
            word_ = None
            for t, x, way in leaves_(c.t, c.value, ()):
                x, k = self.at_hand(x), 8 * self.bytes(c.t, way)
                n = 8 * self.g.size(t) if t != "bool" else 8
                x = self.op(whole, f"({whole})({f'raw_{t}($0)' if real(t) else f'(u{n})$0'})" + f"<<{k}" * (k > 0), self.plain(t, x))
                word_ = x if word_ is None else self.op(whole, "$0|$1", word_, x)
            return self.step("store", self.piece(c, "whole", whole), c.off, word_)
        for t, x, way in leaves_(c.t, c.value, ()):
            if x != (*first[:2], way, t):
                x = self.plain(t, self.at_hand(x))
                kind = "u8" if t == "bool" else self.g.tag(t) if self.g.flat(t) else t
                self.step("store", self.piece(c, way, kind), c.off, x if kind == t else self.op(kind, f"({kind})$0", x))

    def apart(self):
        """No place that a turn changes may be one that it also uses under another name."""
        changed = lambda v: v.n in self.changed or bool(v.adds)      # a sum of numbers that are known now takes no step
        for v in self.vars.values():
            if v.fixed and changed(v):
                key = "moves", v.p.root, v.p.way, v.p.c
                if key in self.carried:
                    raise Beyond("it looks for an element by a number that changes")
                raise Again(key)
        cells, seen = {}, []
        for c in self.cells.values():
            inside = ("in", None) if listed(c.p.t) else None
            cells[c.key] = [(root, (*way, inside)) for root, way in c.p.places()], cells.get(c.key, (0, False))[1] or getattr(c, "written", False)
        all_ = [*cells.values(), *((v.p.places(), changed(v)) for v in self.vars.values() if v.fixed is not True)]
        for k, (places, new) in enumerate(all_):
            if new and any(j != k and r == root and meet(w, way) != "no" for j, (more, _) in enumerate(all_) for r, w in more for root, way in places):
                raise Beyond("it changes something that it may also use under another name")
        off = {}
        for kind, *a in self.steps:
            if kind == "store" and off.setdefault(a[0], a[1]) != a[1]:
                raise Beyond("a turn changes two elements of an array")
        if any(kind == "load" and a[2] < off.get(a[1], a[2]) for kind, *a in self.steps):
            raise Beyond("a turn needs what one before it has done")


def text(turn, x):
    """An expression as the checker reads it."""
    kind = x[0]
    go = lambda y: text(turn, y)
    if kind == "c":
        t = turn.c(x[1])
        return f"low {BITS.get(t, 1)} lit {x[2]}" if t[0] in "ub" else f"op 0 {turn.literal(x)} lit 0 lit 0"
    if kind == "t":
        return f"tmp {x[1]}"
    if kind == "v":
        return f"var {x[1]}"
    if kind == "turn":
        return "turn"
    if kind in ("low", "wide"):
        return f"low {x[1]} {go(x[2])}"
    if kind == "pick":
        return f"pick {go(x[1])} {go(x[2])} {go(x[3])}"
    assert kind == "op", kind
    return f"op {x[1]} {x[2]} {' '.join(go(y) if y else 'lit 0' for y in x[3:5])}"


def core(turn, sizes):
    """All of it, without what nobody needs in the end."""
    used, out = set(), []

    def look(x):
        if isinstance(x, tuple):
            if x[0] == "t":
                used.add(x[1])
            elif x[0] != "c":
                for y in x[1:]:
                    look(y)
    for s in reversed(turn.steps):
        if s[0] == "tmp" and s[1] not in used:
            continue
        for x in s[1:]:
            look(x)
        out.append(" ".join([s[0], *(text(turn, x) if isinstance(x, tuple) else str(x) for x in s[1:])]))
    line = lambda name, items: f"{name} {len(items)} {' '.join(items)}\n"
    return (line("vars", ["u64" if v.most else turn.c(v.t) for v in turn.vars.values()]) + line("pieces", [f"{t} {far}" for _, t, far, _, _ in turn.pieces.values()]) + line("tmps", turn.tmps)
            + line("sizes", [f"{k} {int(once)}" for k, once in sizes]) + "\n".join(reversed(out)) + "\nend\n")


def calm(turn):
    """Can nothing stop in these turns? Then the checker prints a plain loop for any number of them."""
    return not turn.leaving and not any(s[0] in ("stop", "add") for s in turn.steps)


def worth(turn, all_):
    """Why blocks of this are not likely to be faster, if so. `all_` is what rows.py says about its variables. Nothing here has to be right for an answer to be, and what it goes by was measured: LLP 0068.007."""
    if not turn.cells:
        return "it uses no element of an array"
    stores = [s for s in turn.steps if s[0] == "store"]
    far = {n for n, _, far, *_ in turn.pieces.values() if far != "0"}
    if any(s[1] in far for s in stores):
        return "it changes parts of large records, and there are no vectors for that"
    uses, todo = {}, [x for s in turn.steps if s[0] not in ("tmp", "load") for x in terms(s[1:])]
    while todo:                                             # what nobody needs is not there for C either
        x = todo.pop()
        uses[x] = uses.get(x, 0) + 1
        if uses[x] == 1:
            todo += terms(turn.how(x))
    if sum(x[0] == "t" for x in uses) > MUCH:
        return "there is much to do in each turn, and nothing is won then"
    if far and any(d[0] == "op" and "(u64)$0*" in d[2] for d in map(turn.how, uses)):
        return "it multiplies numbers of 64 bits from parts of large records, and there are no vectors for that"
    if any(how == "*" or how and real(v.t) for v in turn.vars.values() for how in [all_.get(v.n)]):
        return "a turn needs what the one before it has worked out"
    return None


def ends(t):
    """The least number of a type and the largest one."""
    return (0, (1 << BITS[t]) - 1) if t[0] == "u" else (-(1 << BITS[t] - 1), (1 << BITS[t] - 1) - 1)


def terms(x):
    """The terms in an expression, without what they come from."""
    if isinstance(x, tuple) and x:
        if x[0] in ("t", "v"):
            yield x
        elif x[0] != "c":
            for y in x[1:]:
                yield from terms(y)


UNBUILT = "the checker is not built. Run `lake build` in r/blocks"


def turn_of(outer, s, t):
    """What a turn of this loop does."""
    if t[0] != "u":
        raise Beyond("its turns have numbers that may be below zero")
    carried = set()
    while True:
        try:
            return Turn(outer, s, t, carried)
        except Again as e:
            carried.add(e.args[0])


def ahead(outer, s, i, last, t):
    """C that does as many turns of this loop as it can, and leaves `i` where the loop as it was written has to go on. A loop that can be left may well be left soon, so
    there it also says how many turns to do as they were written before this."""
    g, at = outer.g, s[1]
    if not TOOL.exists():
        g.slow[at] = UNBUILT
        return [], 0
    try:
        turn, lo, hi = turn_of(outer, s, t), outer.const(s[3]), outer.const(s[4])
        if (turn.few or None not in (lo, hi) and hi - lo < 2 * SMALL) and not calm(turn):
            raise Beyond("it never has many turns")
        all_ = folds(turn)
        if all_ is None:
            raise Beyond("what it keeps from turn to turn is not just sums, maxima and the like, and Clang makes mistakes with that")
        if why := "" if calm(turn) else worth(turn, all_):
            raise Beyond(why)
    except Beyond as e:
        g.slow[at] = str(e)
        return [], 0
    except (Wrong, LookupError, TypeError, ValueError, AttributeError) as e:      # a mistake in the program, and the loop as it was written tells of it. Or one in here, and then tests/loops.py does
        g.slow[at] = f"the compiler broke: {e!r}"
        g.refused.append(g.slow[at])
        return [], 0
    return called(turn, all_, i, last, t)


def called(turn, all_, i, last, t):
    g, b, runs = turn.g, turn.b, calm(turn)
    sizes = [(SMALL, True)] * turn.leaving + [(turn.large, False)] * (turn.large > SMALL) + [(SMALL, False)]
    said = core(turn, sizes)
    name = f"own_{hashlib.sha256(said.encode()).hexdigest()[:16]}{INSIDE * bool(runs or promise(b.d) and promise(b.d)[2])}"
    g.own.setdefault(name, (said, b.now))
    out, put = [], lambda text: out.append(g.mark(b.now) + "    " + text)
    # An `i + n` that a turn works out has to fit its word. So there are no turns here for which it does not.
    top = min([FAR, *((1 << n) - far for n, far in turn.high.items())])
    sure = [*right_with(turn, all_), f"{i} < {last}" + f" && {last} - {i} >= {SMALL} && !FEW({last} - {i}, {LARGE})" * (not runs), *[f"{i} >= {turn.low}"] * bool(turn.low), *([f"{i} < {top}ull"] if top < 1 << BITS[t] else []), *dict.fromkeys(x.replace("{last}", last) for x in turn.guards)]
    for v in turn.vars.values():
        if v.most:                                          # not too large to begin with
            half = 1 << BITS[v.t] - 2
            sure.append(f"{v.p.c} <= {2 * half}ull" if v.t[0] == "u" else f"{v.p.c} >= -{half}ll && {v.p.c} <= {half}ll")
    put(f"if ({' && '.join(sure)}) {{")
    top = f"({last} < {top}ull ? {last} : {top}ull)" if top < 1 << BITS[t] else last
    few = [min(((1 << BITS[v.t] - 2) - 1) // v.most, 1 << 32) for v in turn.vars.values() if v.most]
    if few:
        put(f"const u64 {i}_ = {i}, {i}_end = {top};")
        top = f"({i}_end - {i} < {min(few)}ull ? {i}_end : {i}_ + {min(few)}ull)"
    ends_ = [f"HIDDEN_({x})" if BITS[t] == 64 else x for x in (i, top)]      # how many turns there are may stand in a product: see `HALVES` in rt.h
    args, back = [f"(i64){x}" for x in ends_], []
    was = lambda v: hidden(v.t, f"(u32){v.p.c}" if v.p.c.endswith(".why") else v.p.c)        # that may have a register of its own, but is no larger
    for v in turn.vars.values():
        if v.most:                                          # see Turn.shifted
            own = b.fresh("now")
            put(f"u64 {own} = 0;")
            args.append(f"&{own}" if v.n in turn.changed else own)
            back.append(f"{v.p.c} = ({v.t})((u64){v.p.c} + {own} + ((u64){i} - {i}_) * (u64)({v.shift}ll));")
        elif v.n in turn.changed:                           # its place is never told to anybody, or C would have to look there again and again
            own = b.fresh("now")
            put(f"{turn.c(v.t)} {own} = {was(v)};")
            args.append(f"&{own}")
            back.append(f"{v.p.c} = {f'({b.g.c(v.t)})' * b.g.flat(v.t)}{own};")
        else:
            args.append(was(v))
    put(" ".join(turn.sized))
    rows = {}                                               # that parts lie in the same records is all that C may know: else it looks if they overlap, they do, and it makes no vectors
    for _, _, _, (a, base, z), size in turn.pieces.values():
        if not z:
            args += [f"HIDDEN_({a}{base}{z})", size]
            continue
        if base not in rows:
            rows[base] = b.fresh("rows")
            put(f"__auto_type {rows[base]} = HIDDEN_({base});")
        args += [f"{a}{rows[base]}{z}", size]
    put(f"{i} = ({t}){name}({', '.join(args)}); {' '.join(back)} }}")
    wide = max([8, *(BITS.get(t, REALS.get(t, 8)) for _, t, *_ in turn.pieces.values())])
    return out, turn.leaving and wide // 4


def asked(g, names):
    """The C of the loops that the checker takes. If it can't read the text of one, it says nothing about the others, so then each is asked for alone."""
    done = sp.run([TOOL, "ahead"], input="".join(f"ahead {name} {g.own[name][0]}" for name in names), capture_output=True, text=True)
    if done.returncode and len(names) > 1:
        each = [asked(g, [name]) for name in names]
        return {k: v for got, _ in each for k, v in got.items()}, {k: v for _, why in each for k, v in why.items()}
    lines, got = done.stdout.splitlines(), {}
    while lines and not done.returncode:
        say, name, about, *_ = [*lines.pop(0).split(" ", 2), "", ""]
        if say == "yes" and name in g.own:
            got[name], lines[:int(about)] = "\n".join(g.mark(g.own[name][1]) + x for x in lines[:int(about)]), []
    return got, {names[0]: ": " + " ".join(done.stderr.split())[:200]} if done.returncode else {}


def settle(g):
    """Ask the checker about all loops of a program at once, and put the C that it gives where helpers are."""
    if not g.own:
        return
    got, why = asked(g, list(g.own))
    for name in g.own:                                      # without a yes there are no turns that this does
        g.helpers[name] = f"static {'INLINE' if name.endswith(INSIDE) else '__attribute__((noinline, preserve_most))'}\n{got[name]}" if name in got else f"#define {name}(i, ...) (i)"
    for name in g.own:
        if name not in got:
            g.refused.append(name)
            if g.slow is not None:
                g.slow[g.own[name][1]] = f"the checker doesn't take it{why.get(name, '')}"
