"""`stops`: can a check in this function fail, whatever the function is given?

Each function is asked about by itself, in C that has no loops and no large arrays, so that the prover soon has an answer.

- A loop is one turn of it, from any state that `keep` allows. All that a turn may change is anything at that point.
- A call is what the other function `needs` and `gives`. In between, all that it may change becomes anything. Only a
  function without a loop, without `edit` and without `gives` is seen through.
- A large array is a number that stands for its content. The same number and the same index give the same element, and
  that is all that is known about it. Whoever writes to the array gives it a new number.
- A list that grows is such a number and a length, and the length is known exactly. Where it lies is no question here:
  that no name is left for a place that it had before is what the compiler makes sure of. See lists.py. If a call or a
  loop does nothing to a list but add to it, it is at least as long afterwards, so a number that led into it still does.

So the prover sees every run that there is, and some that there are not. If it finds no check that fails, none ever does."""
import os
import re
import subprocess as sp
import sys
import tempfile
import time
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from types import SimpleNamespace

from body import Body, nowhere
from change import ChangesShown
from content import PLACES, Content, Near, again, machinery, placed
from counts import CountsShown
from each import EachShown
from folds import Folds, FoldsShown, folding
from generic import STD, adopt, once_each, said, tidiers
from guess import HEAD, SOON, Guess, apart, better, with_
from names import AT_ONCE, ALL, FACTS, KINDS, LONG, MEMORY, MORE, NEEDS, NO_CASE, TWO, Frame, Name, dies, ends_with, facts, meet, nodes
from keys import KeysShown
from laws import HERE, look_at_all, needed, types_of
from points import At, Points
from race import NUMBERS, UNSEEN, Race
from remember import CODE, Said, place, remembered, run
from products import C as PRODUCTS, Products
from progress import Progress, rankings
from program import BITS, CHECKED, REALS, Program, called, cid, listed, loan, long_, number, real, say, vec, waits, word
from pure import Pure
from raw import begun, on_word
from reals import SUMS
from share import SharesShown
from syntax import Wrong
from telling import at_the_door, open_check
from unseen import BODY, blind, only_words

THREAD = 512 << 10                                          # the stack of a second thread on a Mac. Few systems give less
RING, MANY_CALL, PATIENT = 32, 8, 30                        # so many functions that call each other are asked about for the sake of one, from so many on they are told of together, and seconds
DEEP, HALVES = 1000, 65                                     # how deep calls may go: each one takes room, and there is an end to it. And if each has at most half
NO = "__CPROVER_assume(0)"


def loops(body):
    return isinstance(body, (tuple, list)) and (body[:1] in (("while",), ("for",)) or any(loops(x) for x in body))


class Marked(Body):
    """A function as `build` sees it, with a mark on every check."""

    def code(self, kind, at):
        return f"AT({super().code(kind, at)})"


class Plain(Program):
    laws = {}                                               # those that are asked about, and what makes their bodies: see lawful.py

    def body(self, d):
        return self.laws.get(d[2], Marked)(self, d)


class Model(Points, Pure, Folds, Program):
    """A program as a proof sees it."""

    def __init__(self, *args):
        super().__init__(*args)
        self.tables, self.writes, self.circles = 0, {}, {}  # writes: for each function, what of its parameters it may change
        self.direct, self.below, self.named = {}, {}, {}    # who calls whom, and all that each one leads to
        self.sites, self.knowns, self.contents, self.kept_alive, self.values = 0, {}, {}, [], {}      # see content.py, points.py and counts.py
        self.any_facts = any(d[0] == "struct" and d[4] for d in self.decls.values())
        self.plain = Plain(*args)
        look_at_all(self.plain)                             # which copies for other types are there? Those that laws ask for count too
        adopt(self, self.plain)

    laws = {}

    def body(self, d):
        return self.laws.get(d[2], Proof)(self, d)

    def function(self, d):
        name = self.cname(d)
        if name not in self.made:
            others, self.errors = self.errors, []
            got = super().function(d)
            got["why"] = self.errors[0].what if self.errors else None       # what a proof cannot do yet
            if got["why"]:
                self.writes.pop(name, None)                 # so nobody knows what it writes to
            self.errors = others
        return self.made[name]

    def lost(self, d):
        """The checks in the finished code of a function that are not in the question about it. There must be none: whatever a
        proof does not look at, it cannot vouch for. Only what the function needs is somebody else's to make sure of, and that C gives a sum one of its cases is up to C."""
        there, here = ({int(x) for x in CODE.findall(re.sub(r"\bSHORT\(AT\(\d+\)\)", "", g.function(g.decls[d[2]])["text"]))} for g in (self.plain, self))      # that one only notes where memory ran out
        needs = {s[1] for s in facts(d[5], "needs")}        # nothing else stands in these lines
        return {x for x in there if x >> 24 not in (0, NO_CASE) and x & 0xffffff not in needs} - here

    def table(self, d):
        """What is in a large table is a number, and C has no such constants."""
        t, name = super().table(d)
        if self.hazy(t) and self.consts[name].startswith("static const "):
            self.consts[name] = f"#define {name} (({self.c(t)}){self.consts[name].split(' = ', 1)[1].rstrip(';')})"
        return t, name

    def vague(self, t):
        """Is this an array that is only a number here?"""
        return isinstance(t, tuple) and t[0] == "array" and (t[2] > 16 or (self.size(t) or 0) >= 1024)

    def hazy(self, t):
        """Is there something in here that is only a number?"""
        if listed(t):
            return True
        if not isinstance(t, tuple) or self.flat(t):
            return False
        parts = [t[1]] if t[0] in ("array", "or") else [x for _, x in self.fields(t)] if t[0] == "struct" else [x for _, fs in self.cases(t) for _, x in fs] if t[0] == "enum" else []
        return loan(t) or self.vague(t) or any(self.hazy(x) for x in parts)

    def clear(self, d):
        """Do callers see through this one?"""
        return d[0] != "extern" and not loops(d[5]) and not waits(d[5]) and not ends_with(d) and not self.circle(d[2]) and all(mode == "read" for mode, _, _ in d[3])

    def leads(self, name):
        """The functions that this one calls. The calls are those of the finished code, so that none is overlooked, however it is written."""
        if name not in self.direct:
            called = self.plain.function(self.plain.decls[name])["calls"]
            if not self.named or any(c not in self.named for c in called):          # a function for many types gets its copies on the way
                self.named = {self.cname(d): d[2] for d in self.fns("fn", "pub")}
            self.direct[name] = {self.named[c] for c in called if c in self.named}
        return self.direct[name]

    def under(self, name):
        """All that this one leads to."""
        if name not in self.below:
            out, todo = set(), [name]
            if name in self.laws:                           # what it is given goes through some functions first
                plain, names = self.plain, {self.cname(d): d[2] for d in self.fns("fn", "pub")}
                out |= {names[c] for c in tidiers(plain, plain.params(plain.decls[name])) if c in names}
                todo += out
            while todo:
                more = self.leads(todo.pop()) - out
                out |= more
                todo += more
            self.below[name] = out
        return self.below[name]

    def circle(self, name):
        """The functions that call this one and are called by it, however indirectly. Nearly always there are none."""
        if name not in self.circles:
            back = {}
            for m in self.under(name):
                for n in self.leads(m):
                    back.setdefault(n, []).append(m)
            ring, todo = set(), [name]
            while todo:
                more = {m for m in back.get(todo.pop(), ())} - ring
                ring |= more
                todo += more
            for m in ring or [name]:                        # one ring for all that are in it
                self.circles[m] = ring
        return self.circles[name]

    def typedef(self, t, name):
        if self.vague(t):
            return f"typedef struct {{ {self.content(t[1])} v; }} {name};"
        if loan(t):
            return f"typedef struct {{ {self.content(t[1])} v; u64 off; u32 len; }} {name};"
        if listed(t):
            return f"typedef struct {{ {self.content(t[1])} v; u32 len; }} {name};"
        return super().typedef(t, name)

    def fair(self, t, x):
        """C that rules out what a value cannot be."""
        if t == "bool":
            return f"__CPROVER_assume({x} == 0 || {x} == 1);"
        if listed(t):
            return f"__CPROVER_assume({x}.len <= MOST); {self.on('even', t[1])}(&{x}.v);"
        if isinstance(t, str) or vec(t):
            return ""
        if self.vague(t):
            return f"{self.on('even', t[1])}(&{x}.v);"
        if loan(t):
            return f"{x}.off = 0; __CPROVER_assume({x}.len <= MOST); {self.on('even', t[1])}(&{x}.v);"
        if t[0] == "or":
            return f"__CPROVER_assume({x}.why <= {len(self.cases(t[2]))}); " + (self.fair(t[1], x + ".x") if t[1] else "")
        if t[0] == "array":
            i = f"i{x.count('[')}"                          # one for each array that this is in
            inner = self.fair(t[1], f"{x}.a[{i}]")
            return f"for (u32 {i} = 0; {i} < {t[2]}; {i}++) {{ {inner} }}" if inner else ""
        if t[0] == "struct":
            return " ".join(filter(None, (self.fair(f, f"{x}.{cid(n)}") for n, f in self.fields(t))))
        if self.flat(t):
            return f"__CPROVER_assume({x} < {len(self.cases(t))});"
        return f"__CPROVER_assume({x}.tag < {len(self.cases(t))});" + "".join(
            f" if ({x}.tag == {i}) {{ {self.fair(f, f'{x}.u.{cid(k)}.{cid(n)}')} }}" for i, (k, fs) in enumerate(self.cases(t)) for n, f in fs)

    def helper(self, what, t):
        """any: a value of this type, whatever it is. see: the one that has this content. get: an element of an array. same: do we
        know that these are the same? eq: what `==` says, which may be yes although we do not know it."""
        c = self.c(t)
        name = f"{what}_{c}"
        if what == "alike" and not isinstance(t, str):      # nobody may count on more than `==` says of what has no floats
            what, name = ("alike", name) if self.reals(t) else ("eq", f"eq_{c}")
        if what == "number" or isinstance(t, str) or name in self.helpers:
            return super().helper(what, t)
        self.helpers[name] = ""
        sub = lambda x: self.helper(("alike" if real(x) else "eq") if what == "same" and isinstance(x, str) else what, x)
        if what == "any":
            text = f"{c} nondet_{c}(void); static {c} {name}(void) {{ {c} x = nondet_{c}(); {self.fair(t, 'x')} return x; }}"
        elif what == "get":
            if self.flat(t):
                text = f"static u32 {name}(VER v, u32 i) {{ u32 x = get_u32(v, i); __CPROVER_assume(x < {len(self.cases(t))}); return x; }}"
            elif only_words(self, t):      # one function for all of it: every two calls of one are compared, whatever they read
                text = f"{c} __CPROVER_uninterpreted_{c}(VER v, u32 i); static {c} {name}(VER v, u32 i) {{ if (!v) return ({c}){{0}}; {c} x = __CPROVER_uninterpreted_{c}(v, i); {self.fair(t, 'x')} return x; }}"
            else:
                text = f"VER __CPROVER_uninterpreted_in_{c}(VER v, u32 i); static {c} {name}(VER v, u32 i) {{ return {self.helper('see', t)}(v ? __CPROVER_uninterpreted_in_{c}(v, i) : 0); }}"
        elif what == "see":
            get = lambda x, i: f"{self.helper('get', x)}(v, {i})"
            if self.vague(t):
                L = [f"x.v = {self.on('from', t[1])}(v);"]
            elif listed(t):                                 # two lists may have the same elements up to where the shorter one ends
                self.helpers["within"] = "VER __CPROVER_uninterpreted_within(VER v); static VER within(VER v) { return v ? __CPROVER_uninterpreted_within(v) : 0; }"
                L = [f"x.v = {self.on('from', t[1])}(within(v)); x.len = get_u32(v, 0); __CPROVER_assume(x.len <= MOST);"]
            elif t[0] == "array":
                L = [f"for (u32 i = 0; i < {t[2]}; i++) x.a[i] = {get(t[1], 'i')};"]
            elif t[0] == "struct":
                L = [f"x.{cid(n)} = {get(f, i)};" for i, (n, f) in enumerate(self.fields(t))]
            elif self.flat(t):
                L = [f"x = {get(t, 0)};"]
            else:
                L = [f"x.tag = get_u32(v, 0); __CPROVER_assume(x.tag < {len(self.cases(t))});"]
                L += [f"if (x.tag == {i}) x.u.{cid(k)}.{cid(n)} = {get(f, 1 + 100 * i + j)};" for i, (k, fs) in enumerate(self.cases(t)) for j, (n, f) in enumerate(fs)]
            text = f"static {c} {name}(VER v) {{ {c} x; {' '.join(L)} return x; }}"
        else:                                               # eq: equal numbers are equal contents, and others may be
            maybe = " || nondet_bool()" if what != "same" else ""
            if what == "eq" and self.reals(t):              # the same content may have NaN in it, and that isn't equal to itself
                maybe = " && nondet_bool() || nondet_bool()"
            if self.vague(t):
                L = [f"return {self.alike(t[1], what, maybe)};"]
            elif listed(t):
                L = [f"return a->len == b->len && ({self.alike(t[1], what, maybe)});"]
            elif loan(t):                                   # one may be older than what is there now
                L = ["return a->len == b->len && nondet_bool();"]
            elif t[0] == "array":
                L = [f"for (u32 i = 0; i < {t[2]}; i++) if (!{sub(t[1])}(&a->a[i], &b->a[i])) return 0;"]
            elif t[0] == "struct":
                L = [f"if (!{sub(x)}(&a->{cid(n)}, &b->{cid(n)})) return 0;" for n, x in self.fields(t)]
            elif t[0] == "or":
                L = ["if (a->why != b->why) return 0;"] + ([f"if (!a->why && !{sub(t[1])}(&a->x, &b->x)) return 0;"] if t[1] else [])
            elif self.flat(t):
                L = ["if (*a != *b) return 0;"]
            else:
                L = ["if (a->tag != b->tag) return 0;"] + [f"if (a->tag == {i} && !{sub(x)}(&a->u.{cid(k)}.{cid(n)}, &b->u.{cid(k)}.{cid(n)})) return 0;"
                                                          for i, (k, fs) in enumerate(self.cases(t)) for n, x in fs]
            text = f"static bool {name}(const {c} *a, const {c} *b) {{ {' '.join(L)} return 1; }}"
        self.helpers[name] = text                           # after those that it calls
        self.helpers[name] = self.helpers.pop(name)
        return name

    def alike(self, t, what, maybe):
        """C that says if two contents are the same, as far as that is known."""
        return f"{self.on('like', t)}(a->v, b->v)" if what == "same" else f"({self.on('id', t)}(a->v) == {self.on('id', t)}(b->v){maybe})"

    def seen_as(self, have, want):
        """The number for the same bytes as something else. Nothing more is known about how the two hang together."""
        name = f"{self.c(have)}_as_{self.c(want)}"
        self.helpers[name] = f"VER __CPROVER_uninterpreted_{name}(VER v, u32 i); static VER {name}(VER v, u32 i) {{ return v ? __CPROVER_uninterpreted_{name}(v, i) : 0; }}"
        return name


class Proof(Progress, Guess, Content, EachShown, ChangesShown, CountsShown, FoldsShown, KeysShown, SharesShown, Products, Body):
    """What a function does, as a proof sees it.

    A place is `exact` if its C text is where it really is. Everything in a large array is not. `near` is the number of the
    array or loan that it is in, and `seen` the name through which it is seen, if that name has a copy of its own. `frozen`
    is a piece without a name: it shows what was there when it was made."""

    parts = False

    def __init__(self, g, d):
        super().__init__(g, d)
        self.wrote, self.roots = [], {}                     # what has been written to, and the type of every variable
        self.spots, self.standing, self.moved_on, self.moves = {}, {}, {}, 0       # which place each number has, how often a variable was written to, and in how many loops we were
        self.given_names = dict(self.path[0].names)
        self.claims = False                                 # is this something that has to be shown?
        self.lens = {}                                      # which lists are equally long: see folds.py
        self.cuts = set()                                   # pieces whose elements have the numbers of what they are cut from
        self.were = set()                                   # pieces that hold what was there at some time, for `old`
        self.seen_once, self.first_of, self.telling = {}, {}, {}      # telling: of which record's list a piece is that somebody is given
        self.lent_lists = {n.c for n in self.given_names.values() if loan(n.t)}
        self.starts = {c: "0" for c in self.lent_lists}     # see folds.py
        self.counts = any(x[0] == "call" and x[2][:1] == ("name",) and x[2][2] in ("count", "same_items") for x in nodes(d[5]))
        for n in self.path[0].names.values():
            self.roots[n.root] = n.t
            self.as_place(n, exact=not loan(n.t), near=Near(f"{n.c}.v", n.t[1]) if loan(n.t) else None)

    def as_place(self, p, exact, near=None, seen=None, frozen=False):
        p.exact, p.near, p.seen, p.frozen = exact, near, seen, frozen
        return p

    def like(self, q, p):
        q.span, q.fields, q.apart = p.span, p.fields, p.apart
        return self.as_place(q, p.exact, p.near, p.seen, p.frozen)

    def known(self, p):
        """The same place where C can point at it, if need be as a copy."""
        if p.exact:
            return p
        q = self.as_place(Name(p.t, self.hold(p.t, p.c), p.mode, p.root, p.way, more=p.more), False, p.near, p.seen, True)
        q.into, q.span, q.fields, q.apart = p.into, p.span, p.fields, p.apart
        return q

    def code(self, kind, at):
        return f"AT({super().code(kind, at)})"

    def dry(self, job):
        wrote, seen = list(self.wrote), dict(self.seen_once)
        try:
            return super().dry(job)
        finally:
            self.wrote, self.seen_once = wrote, seen         # what it has seen is gone, with the text

    def local(self, node, name, t, at=None, stack=True):
        c = super().local(node, name, t, at, stack)
        self.roots[c] = t
        return c

    def own(self, t, c, *more):
        x = super().own(t, c, *more)
        self.roots[x] = t
        return x

    # Places.
    def place(self, e):
        p = super().place(e)
        return p if hasattr(p, "exact") else self.as_place(p, not loan(p.t), frozen=loan(p.t))

    def look(self, e):
        """All of it at once: to make up a large element anew for each of its pieces is most of what the prover would do."""
        p = self.place(e)
        return p if number(p.t) else self.known(p)

    def p_dot(self, e, p):
        q = self.like(super().p_dot(e, p), p)
        q.fields = (*p.fields, e[3]) if p.fields is not None else None
        return q

    def content(self, p):
        """The number of what an array or a loan holds, and where in there it starts."""
        return (Near(f"{p.c}.v", p.t[1]), f"{p.c}.off" if loan(p.t) else "0") if loan(p.t) or self.g.vague(p.t) or listed(p.t) else (Near(self.content_of(p.t, p.c) if "ix(" not in p.c else self.anew(p.t[1]), p.t[1]), "0") if p.t[0] == "array" else (None, "0")

    def inner(self, p):
        """How to tell that something in here has been written to."""
        return p.near or (Near(f"{p.c}.v", p.t[1]) if p.exact and (self.g.vague(p.t) or listed(p.t)) else None)

    def index(self, e, at):
        """Its checks count even if nobody reads what is there."""
        c, self.near = super().index(e, at), ""
        if self.settled(c):
            return c
        x = self.hold("u64", c)
        self.standing[x] = c
        return x

    def still_so(self, p, mark, at):
        if p.frozen and len(self.wrote) > mark:
            self.fail(at, "a proof cannot follow a piece whose index changes something, so give the index a name")

    def p_at(self, e, p):
        if vec(p.t):
            return self.as_place(super().p_at(e, p), True)
        mark, within = len(self.wrote), self.within
        if isinstance(p.t, tuple) and p.t[0] == "array" and not self.g.vague(p.t):
            p = self.known(p)
            q = self.like(super().p_at(e, p), p)
            q.fields = None
            if "ix(" in q.c:
                q.c = q.c[:q.c.rindex("ix(")] + self.hold("u64", q.c[q.c.rindex("ix("):-1]) + "]"
        else:
            q, (v, off) = super().p_at(e, p), self.content(p)
            i = q.c[3:-1]                                   # it was AT[i]
            what = re.sub(r"^ix\((.*), .*?, AT\(\d+\)\)$", r"\1", i)
            what = self.standing.get(what, what)
            i = self.hold("u64", i) if "ix(" in i or self.g.any_facts and not self.settled(i) else i
            if long_(p.t):
                self.still_so(p, mark, e[1])
                return self.somewhere(q, p, self.at(q.t, v, self.see(q.t, self.hold("u32", "any_u32()"))))
            there = self.see(q.t, f"{off} + {i}", what=f"{off} {what}") if within is None else At(f"{off} + {i}")
            q.c = self.at(q.t, v, there) if within is None else f"ELEMENT({within}, {self.g.on('at', q.t)}, {v}, {there})"
            self.number = i if off == "0" else f"(u32)({off} + {i})"
            self.as_place(q, False, self.inner(p), p.seen, p.frozen)
            self.spanned(q, p, q.t, there, "1")
        self.still_so(p, mark, e[1])
        return q

    def somewhere(self, q, p, c):
        """A place in an array whose elements have too large a number to be told apart here. So what is read there is any element, and what is written there makes all of it unknown."""
        self.as_place(q, False, self.inner(p), p.seen, p.frozen)
        q.c, q.span, q.fields, q.apart = c, None, None, True
        return q

    def elements(self, p, at, whole=True):
        base, n = super().elements(p, at, whole)
        return ("AT", n) if loan(p.t) or self.g.vague(p.t) or listed(p.t) else (base, n)

    def steady(self, base, n, p, mark):
        if len(self.out) > mark and "ix(" in base:
            self.fail(self.now, "a proof cannot follow a place whose index calls something")
        return base, n

    def soon(self, xs, i):
        """Nothing happens there that anybody could see. But working out the number may fail."""
        if not self.settled(i):
            self.put(f"(void)({i});")

    def any_nan(self, t, c, deep=0):
        """Which NaN it is shows in the bytes, and nobody promises that: a processor may keep what went in, and the next one doesn't. So here it is any."""
        if real(t):
            return f"if ({c} != {c}) {c} = some_nan_{t}();"
        if not self.g.with_reals(t):
            return ""
        if vec(t) or t[0] == "array":
            return f"for (u32 z{deep} = 0; z{deep} < {t[2]}; z{deep}++) {{ {self.any_nan(t[1], c + ('' if vec(t) else '.a') + f'[z{deep}]', deep + 1)} }}"
        return " ".join(filter(None, (self.any_nan(x, f"{c}.{cid(n)}", deep) for n, x in self.g.fields(t))))

    def p_cut(self, e, p):
        _, at, _, lo, hi, plus = e
        mark, (_, n) = len(self.wrote), self.elements(p, at, False)
        t = self.vast(e, p)
        if t:
            i, s = self.index(lo, at), self.fresh()
            self.still_so(p, mark, at)
            self.put(f"if ({i} > {p.t[2] - t[2]}ull) {f'goto {self.orelse}' if self.orelse else self.stop(3, at)};")
            return self.unseen(p, t, s)
        (_, i, _), (_, j, _) = self.together([lambda: ("u64", self.index(lo, at)), lambda: ("u64", self.index(hi, at))])
        self.still_so(p, mark, at)
        t, s, (v, off) = ("loan", p.t[1]), self.fresh(), self.content(p)
        else_ = f"goto {self.orelse}" if self.orelse else self.stop(3, at)
        self.put(f"u64 {s}i = {i}, {s}n = {j}; " + (f"if ({s}i > {n} || {s}n > {n} - {s}i) {else_};" if plus else f"if ({s}i > {s}n || {s}n > {n}) {else_}; {s}n -= {s}i;"))
        if long_(p.t):
            self.put(f"if ({s}n > MOST) {else_};")
        self.put(f"{self.g.c(t)} {s} = {{{self.anew(p.t[1])}, 0, (u32){s}n}};" if long_(p.t) else f"{self.g.c(t)} {s} = {{{v}, {off} + {s}i, (u32){s}n}};")
        self.fixed.add(s)
        if long_(p.t):
            q = self.somewhere(p.step(t, s, (s, "in") if listed(p.t) else (s,)), p, s)
            q.frozen = True
            return q
        self.begins(s, off, i)
        self.cuts.add(s)
        q = self.as_place(p.step(t, s, (s, "in") if listed(p.t) else (s,)), False, self.inner(p), p.seen, True)
        q.direct = q.near == v or p.direct
        return self.spanned(q, p, p.t[1], f"{s}.off", f"{s}.len")

    def unseen(self, p, t, s):
        """All or a part of a long array as a long array."""
        self.put(f"{self.g.c(t)} {s} = {{{self.anew(t[1])}}};")
        self.fixed.add(s)
        q = self.somewhere(p.step(t, s, (s,)), p, s)
        q.frozen = True
        return q

    def p_as(self, e, p):
        at, t = e[1], self.g.type(e[3], e[1], self.find)
        if long_(p.t) and not loan(t):
            self.dry(lambda: super(Proof, self).p_as(e, p))
            return self.unseen(p, t, self.fresh())
        have, want = self.g.size(p.t[1] if loan(p.t) else p.t), self.g.size(t[1] if loan(t) else t)
        if have and have == want and not self.g.hazy(p.t) and not self.g.hazy(t):
            q = self.known(p)
            if vec(p.t):
                q = self.like(Name(p.t, self.hold(p.t, p.c), p.mode), p)
                self.put(self.any_nan(p.t, q.c))
            elif not loan(p.t) and self.g.with_reals(p.t):
                self.put(self.any_nan(p.t, f"(*({self.g.at(p.t)} *)&{q.c})"))
            q = self.like(super().p_as(e, q), p)
            q.fields = None                                 # what is written there isn't written to a field
            return q
        self.dry(lambda: super(Proof, self).p_as(e, p))     # whatever is wrong with it is wrong here as well
        else_ = f"goto {self.orelse}" if self.orelse else self.stop(8, at)
        n = f"{p.c}.len * (u64){have}" if loan(p.t) else f"{have}ull"
        v, off = self.content(p)
        if loan(t):
            if loan(p.t) and have % want:
                self.put(f"if ({n} % {want}) {else_};")
            if loan(p.t) and have > want:
                self.put(f"if ({n} / {want} > MOST) {else_};")
            s, inner = self.fresh(), p.t[1] if p.t[0] in ("array", "loan") else p.t
            if inner != t[1] or v is None:                  # of a word there is no content yet
                v, off = f"{self.g.on('from', t[1])}({self.g.seen_as(inner, t)}({self.number_of(p, v)}, {off}))", "0"
            self.put(f"{self.g.c(t)} {s} = {{{v}, {off}, (u32)({n} / {want})}};")
            self.fixed.add(s)
            return self.as_place(p.step(t, s, (s,)), False, self.inner(p), p.seen, True)
        if loan(p.t):
            self.put(f"if ({n} != {want}) {else_};")
        inner = p.t[1] if loan(p.t) or self.g.vague(p.t) else p.t
        c = f"{self.g.seen_as(inner, t)}({self.number_of(p, v)}, {off})"
        s = self.hold(t, f"{self.g.helper('see', t)}({c})" if not number(t) else f"get_{t}({c}, 0)")
        return self.as_place(p.step(t, s, (s,)), False, self.inner(p), p.seen, True)

    def number_of(self, p, v):
        """The number of a content. Of anything that is no array nobody knows one."""
        return f"{self.g.on('id', v.t)}({v})" if v else "(VER)nondet_u64()"

    def lend(self, t, c):
        if loan(t):
            return t, c
        x = "loan", t[1]
        if listed(t):
            c = c if self.settled(c) or re.fullmatch(r"[\w.()*>\-]+", c) else self.hold(t, c)
            return x, f"(({self.g.c(x)}){{{c}.v, 0, {c}.len}})"
        self.g.piecemeal(t, self.now)
        if not self.g.vague(t) and "(" in c.replace("(*", ""):
            c = self.hold(t, c)                             # its checks count, even if nothing is known of it afterwards
        return x, f"(({self.g.c(x)}){{{f'{c}.v' if self.g.vague(t) else self.content_of(t, c)}, 0, {t[2]}}})"

    def s_place(self, s):
        _, at, mode, name, e = s
        p = self.place(e)
        if mode == "edit" and p.mode not in ("var", "edit"):
            self.fail(at, f"{name} would change something that may not change")
        self.call_it(s, name, p, mode, at)

    def call_it(self, s, name, p, mode, at):
        if mode == "edit" and not p.exact and not p.frozen and self.whole_element(p):        # another name for the same element, so what is written to it is known
            self.path[-1].names[name] = q = self.like(Name(p.t, p.c, "edit", p.root, p.way, kind="place", more=p.more), p)
            q.into = p.into
            return
        there = p.exact and not loan(p.t) and not nowhere(p)        # C can point at it. Of anything else there is a copy
        c = self.local(s, name, ("pointer", p.t) if there else p.t, at if name != "_" else None, False)
        self.put(f"{c} = ({self.g.at(p.t)} *)&{p.c};" if there else f"{c} = {p.c};")
        q = Name(p.t, f"(*{c})" if there else c, mode if p.mode in ("var", "edit") else "read", p.root, p.way, kind="place", more=p.more)
        q.into = p.into
        self.path[-1].names[name] = q = self.like(q, p) if there else self.as_place(q, not loan(p.t), Near(f"{c}.v", p.t[1]) if loan(p.t) else None, q)
        q.apart = p.apart or not there and not (loan(p.t) and self.counted(p))

    def e_str(self, e, want):
        if isinstance(want, tuple) and self.g.vague(want):
            return want, f"(({self.g.c(want)}){{{self.anew(want[1])}}})"
        t, c = super().e_str(e, want)
        return (t, f"(({self.g.c(t)}){{{self.anew(t[1])}, 0, {len(e[2])}}})") if loan(t) else (t, c)

    def listed(self, t, cs):
        if not self.g.vague(t):
            return super().listed(t, cs)
        for c in cs:
            c if self.settled(c) else self.hold(t[1], c)
        return f"(({self.g.c(t)}){{{self.anew(t[1])}}})"

    def still(self, e, t):
        if not self.g.vague(t):
            return super().still(e, t)
        self.g.tables += 1                                  # two tables are not the same one
        return f"{{{self.g.on('from', t[1])}({self.g.tables})}}"

    def whole(self):
        text = super().whole()
        self.g.writes[self.g.cname(self.d)] = {n: list(dict.fromkeys(way for root, way in self.wrote if root == p.root)) for n, p in self.given_names.items()}
        return text

    # What reaches memory.
    def anything(self, t, c):
        return f"{c}.v = {self.anew(t[1])};" if loan(t) or self.g.vague(t) else f"{c} = {self.g.helper('any', t)}();"

    def written(self, p, *more):
        """Something was written to this place. So whatever else shows the same memory may show something else now."""
        told = p.exact or p.near                            # the copy through which it was seen has it already
        self.wrote.append((p.root, (*p.way, *more)))
        for x in re.findall(r"\b\w+\b", p.root):
            self.moved_on[x] = self.moved_on.get(x, 0) + 1
            if more or self.g.hazy(p.t) or not any(dies(k) for k in p.way):      # so a list in there may be longer now
                self.moved_on["len", x] = self.moved_on.get(("len", x), 0) + 1
        self.lose(*self.wrote[-1], p.seen is not None or not told, p.seen if told else None, None if p.apart else p.span, p.near)

    def where(self, root, way):
        """The smallest known place around this one: its type, its C text, and whether it is the place itself. Or MORE, if it is a list that
        only grows."""
        t, c = self.roots.get(root), root
        for k in way:
            if not isinstance(k, (str, int)) or loan(t) or self.g.vague(t) or listed(t):
                return t, c, MORE if k == MORE and listed(t) else False
            t, c = (dict(self.g.fields(t))[k], f"{c}.{cid(k)}") if isinstance(k, str) else (t[1], f"{c}.a[{k}]")
        return t, c, True

    def lose(self, root, way, storage, but=None, span=None, near=None):
        if storage:
            if root not in self.roots:                      # then a proof would go on as if nothing had happened
                self.fail(self.now, "the prover has lost track of what this changes")
            self.around(*self.where(root, way), span, near)
        for f in self.path:
            for n in f.names.values():
                if n.kind == "place" and getattr(n, "seen", None) is n and n is not but and any(r == root and meet(w, way) != "no" for r, w in n.places()):
                    self.put(self.anything(n.t, n.c))

    def around(self, t, c, all_of_it, span=None, near=None):
        """Something here is anything now, or all of it. If it is in a list, that is as long as before, or longer if there is MORE. If it is known where, the rest is as it was."""
        if span and all_of_it is False and (loan(t) or self.g.vague(t) or listed(t)) and span[0] == t[1]:
            here = Near(f"{c}.v", t[1])
            return self.put(f"{here} = {self.g.on('frame', t[1])}({near}, {here}, {span[1]}, {span[2]});") if near and near.t == t[1] and near != here else self.moved(here, span)
        if listed(t) and all_of_it is not True:
            old = all_of_it and self.hold("u32", f"{c}.len")
            self.put(f"{c}.v = {self.anew(t[1])};" + (f" {c}.len = any_u32(); __CPROVER_assume({c}.len >= {old} && {c}.len <= MOST);" if old else ""))
        else:
            self.put(self.anything(t, c))

    def start(self, t, c, unset):
        self.put(f"{c} = {self.g.helper('any', t)}();" if unset else f"{c} = ({self.g.c(t)}){{0}};")

    def wipe(self, p):
        if self.g.owns(p.t):
            self.shaken(p.places(), self.now)
            return self.put_in(p, f"(({self.g.c(p.t)}){{0}})")
        if p.exact:
            self.put(f"{p.c} = ({self.g.c(p.t)}){{0}};" if isinstance(p.t, tuple) else f"{p.c} = 0;")
        elif self.whole_element(p):
            self.put_element(p, f"({self.g.c(p.t)}){{0}}" if isinstance(p.t, tuple) else "0")
        elif p.near:
            span = p.span or loan(p.t) and self.counted(p) and (p.t[1], f"{p.c}.off", f"{p.c}.len")
            if p.near == p.c + ".v" and not loan(p.t):
                self.put(f"{p.near} = {self.g.on('from', p.near.t)}(0);")
            elif loan(p.t) and p.t[1] == p.near.t and (not p.span or p.fields == ()):
                self.moved(p.near, span, "fill", f"({self.g.c(p.near.t)}){{0}}")
            else:                                           # it lies inside of one of these elements
                self.moved(p.near, span)
        self.written(p)

    def store(self, p, v):
        if p.exact:
            self.put(f"{p.c} = {v};")
        else:
            p.put = v = v if self.settled(v) else self.hold(p.t, v)
            if p.near:                                      # it holds something else now, and that much of it is known
                if self.whole_element(p):
                    self.put_element(p, v)
                else:
                    self.moved(p.near, p.span)
                    if isinstance(p.t, str) and re.match(r"(at_\w+\(|(SPOT|ELEMENT)\(\w+, \w+, )" + re.escape(p.near) + ",", p.c) or p.into and self.shown(p):
                        self.assume_same(p.t, p.c, v)
        self.written(p)

    def whole_element(self, p):
        """Is this one element of an array that we follow, or a part of one that can be named?"""
        return p.near and p.span and not loan(p.t) and p.fields is not None and p.span[2] == "1" and p.span[0] == p.near.t

    def put_element(self, p, v):
        """One element is another one now, or a part of it is."""
        t, i, _ = p.span
        if p.fields:
            e = self.fresh("e")
            self.put(f"{self.g.c(t)} {e} = {self.at(t, p.near, i)}; {e}{''.join('.' + cid(k) for k in p.fields)} = {v};")
            v = e
        f = self.g.on("put", t)
        self.put(f"{p.near} = {f}({p.near}, {i}, {v});" if getattr(i, "spot", None) is None else f"{p.near} = PUT({i.spot}, {f}, {self.g.on('set', t)}, {p.near}, {i}, {v});")

    # Lanes come from memory one by one, because memory is made of numbers here.
    def expr(self, e, want=None):
        """Each vector gets a variable: the prover writes out what it is for every lane, and that again for every lane of what is made of it."""
        t, c = super().expr(e, want)
        return (t, c if self.settled(c) else self.hold(t, f"ROUGHLY({self.g.helper('any', t)}, {c})")) if vec(t) else (t, c)

    def element_of(self, p, k):
        if p.t[0] == "array" and not self.g.vague(p.t):
            return f"{p.c}.a[{k}]"
        v, off = self.content(p)
        return f"{self.g.on('at', p.t[1])}({v}, {off} + {k})"

    def loaded(self, t, p, at):
        p = p if p.exact or not (p.t[0] == "array" and not self.g.vague(p.t)) else self.known(p)
        self.long(f"{p.c}.len" if p.t[0] != "array" else f"{p.t[2]}u", t[2], at)
        x = self.hold(t, f"(({self.g.c(t)}){{{', '.join(self.element_of(p, k) for k in range(t[2]))}}})")
        self.in_lanes(p, t, x, f"{t[2]}u")
        return x

    def shorter(self, t, p, at):
        p = p if p.exact or not (p.t[0] == "array" and not self.g.vague(p.t)) else self.known(p)
        n = f"{p.c}.len" if p.t[0] != "array" else f"{p.t[2]}u"
        some = [k for k in range(t[2]) if p.t[0] != "array" or k < p.t[2]]
        x = self.hold(t, f"(({self.g.c(t)}){{{', '.join(f'{k} < {n} ? {self.element_of(p, k)} : 0' for k in some)}}})")
        self.in_lanes(p, t, x, f"({n} < {t[2]}u ? {n} : {t[2]}u)")
        return x

    def laid(self, p, t, v, base):
        if p.t[0] == "array" and not self.g.vague(p.t):
            if p.exact:
                self.put(" ".join(f"{p.c}.a[{k}] = {v}[{k}];" for k in range(t[2])))
            elif p.near:
                self.moved(p.near, p.span)
        elif near := (p.near or self.inner(p)):
            self.moved(near, p.span if p.near and p.near != f"{p.c}.v" else (t[1], self.content(p)[1], t[2]))
            if p.direct:
                for k in range(t[2]):
                    self.assume_same(t[1], f"{self.g.on('at', t[1])}({near}, {p.c}.off + {k})", f"{v}[{k}]")
        self.written(p)

    def rounded(self, op, t, x, y, at):
        return f"{SUMS[op]}_{t}({x}, {y})" if op in SUMS else super().rounded(op, t, x, y, at)

    def update(self, p, named, new):
        self.store(p, new(self.hold(p.t, p.c)))

    def copy(self, p, v):
        if p.near:
            v = v if self.settled(v) else self.hold(p.t, v)
            span = p.span or p.near == f"{p.c}.v" and (p.t[1], f"{p.c}.off", f"{p.c}.len")
            if span:
                self.follow(p.t[1], *span[1:], v)
            self.moved(p.near, span, *(("with", f"{v}.v", f"{v}.off") if p.near.t == p.t[1] else ()))     # or it is a part of an element
        self.written(p)

    # Lists. The rules for them are in lists.py, and this is what they do to what is known.
    def gone(self, *_, **__):
        """That a name is over was looked at before anybody asked for a proof, and here one turn stands for all."""

    def drop(self, c, t):
        """Nobody can see that memory is given back."""

    def nothing(self, t, c):
        """What was handed over has no name any more."""

    def to_change(self, e, at):
        p = self.place(e)
        self.edits += p.places()
        return p, p.c

    def shown(self, p):
        """Does a change of the number around this place show in its C text?"""
        return p.near and re.search(r"[(,] ?" + re.escape(p.near) + ",", p.c)

    def becomes(self, p, v, n):
        """The list there has other content or another length now."""
        if p.exact:
            self.put(f"{p.c}.v = {v}; {p.c}.len = {n};")
        elif self.whole_element(p):
            self.put_element(p, f"({self.g.c(p.t)}){{.v = {v}, .len = {n}}}")
        elif p.near:
            self.moved(p.near, p.span)
            if self.shown(p):
                self.put(f"__CPROVER_assume({self.g.on('like', p.t[1])}({p.c}.v, {v}) && {p.c}.len == {n});")

    def put_in(self, p, v):
        """Something else is there now, and we know what."""
        p.put = v = v if self.settled(v) else self.hold(p.t, v)
        if p.exact:
            self.put(f"{p.c} = {v};")
        elif self.whole_element(p):
            self.put_element(p, v)
        elif p.near:
            self.moved(p.near, p.span)
            if self.shown(p):
                self.assume_same(p.t, p.c, v)
        self.written(p)

    def assume_same(self, t, a, b):
        if word(t) or t == "bool":
            return self.put(f"__CPROVER_assume({a} == {b});")
        if real(t):                                         # NaN isn't equal to itself, and would rule out everything here
            return self.put(f"__CPROVER_assume(bits_{t}({a}) == bits_{t}({b}));")
        self.put(f"__CPROVER_assume({self.g.helper('same', t)}({self.address(t, a)}, {self.address(t, b)}));")

    def more(self, x, n, at):
        self.put(f"if (nondet_bool() || (u64){x}.len + {n} > MOST) {self.otherwise_stop(MEMORY, at)};")

    def itself(self, x, v, t):
        return v, None                                      # what is in there is known, wherever it goes

    def grown(self, p, n, op, *more):
        """The list is longer by so many, and this is known of what is new."""
        old, here = self.hold("u32", f"{p.c}.len"), Near(f"{p.c}.v", p.t[1])
        v = self.fresh("grown")       # `now5` is the name of something in points.py
        self.put(f"{self.g.content(p.t[1])} {v} = {self.g.on(op, p.t[1])}({', '.join([here, old, *([str(n)] if op != 'put' else []), *more])});")
        self.becomes(p, v, f"(u32)({old} + {n})")
        self.written(p, MORE)

    def added(self, p, x, inner, v):
        self.grown(p, 1, "put", v)

    def joined(self, p, x, v):
        self.follow(p.t[1], self.hold("u32", f"{p.c}.len"), f"{v}.len", v)
        self.grown(p, f"{v}.len", "with", f"{v}.v", f"{v}.off")

    def repeated(self, p, x, inner, n, v):
        self.grown(p, n, "fill", v)

    def popped(self, p, x, inner, else_):
        n, v = self.hold("u32", f"{p.c}.len"), self.hold_content(Near(f"{p.c}.v", inner))
        self.put(f"if (!{n}) {else_};")
        last = self.at(inner, v, self.see(inner, f"{n} - 1"))
        r = self.own(inner, last) if self.g.owns(inner) else self.hold(inner, last)
        if p.into and p.into[-1].at is None:                # what was said of it, when it was in there
            self.known_of(p.into[-1].t, p.into[-1].field, p.was[-1][0], r, f"({n} - 1)")
        self.becomes(p, v, f"{n} - 1")
        self.written(p)
        return r

    def removed(self, p, x, inner, n, else_):
        """What the others are now nobody knows, but for what the record says of each."""
        much, v = self.hold("u32", f"{p.c}.len"), self.hold_content(Near(f"{p.c}.v", inner))
        self.put(f"if ({n} >= {much}) {else_};")
        it = self.at(inner, v, self.see(inner, n))
        r = self.own(inner, it) if self.g.owns(inner) else self.hold(inner, it)
        if p.into and p.into[-1].at is None:
            self.known_of(p.into[-1].t, p.into[-1].field, p.was[-1][0], r, n)
        self.becomes(p, self.anew(inner), f"{much} - 1")
        self.written(p)
        return r

    def shortened(self, p, x, inner, n, else_):
        v = self.hold_content(Near(f"{p.c}.v", inner))
        self.put(f"if ({n} > {p.c}.len) {else_};")
        self.becomes(p, v, n)
        self.written(p)

    def taken(self, p):
        r = self.own(p.t, p.c)
        self.put_in(p, f"(({self.g.c(p.t)}){{0}})")
        return r

    def replaced(self, p, v):
        self.put_in(p, v)

    def copy_of(self, t, c, at):
        c = c if self.settled(c) else self.hold(t, c)
        self.put(f"if (nondet_bool()) {self.stop(MEMORY, at)};")
        if not loan(t):
            return self.own(t, c)
        t = "list", t[1]
        return self.own(t, f"(({self.g.c(t)}){{{c}.off ? {self.g.on('with', t[1])}({c}.v, 0, {c}.len, {c}.v, {c}.off) : {c}.v, {c}.len}})")

    def filled_with(self, r, inner, got, at):
        self.more(r, len(got), at)
        self.put(f"{r}.v = {self.anew(inner)}; {r}.len = {len(got)};")
        for i, c in enumerate(got):
            self.assume_same(inner, f"{self.g.on('at', inner)}({r}.v, {i})", c)

    def apart(self, p, size, p2, size2, at):
        """Parts of one array lie apart if neither begins before the other one ends. Of others nobody knows. What comes after that is looked at in any case: fields of one element have the same numbers."""
        meet = []
        for x, y in () if isinstance(p, str) or isinstance(p2, str) else ([(q.near, *q.span) if q.span and q.near and q.near.t == q.span[0] and not q.more else None for q in (p, p2)], (self.part(p), self.part(p2))):
            if x and y and x[0] == y[0]:
                (a, n), (b, m) = ([f"(u64)({k})" for k in z[-2:]] for z in (x, y))
                meet.append(f"{n} && {m} && {a} < {b} + {m} && {b} < {a} + {n}")
        self.put(f"if ({' && '.join([*meet, 'nondet_bool()'])}) {self.otherwise_stop(TWO, at)};")

    def part(self, p):
        """Which array a piece is cut from, where it begins there and how long it is. The array is told by the way there without its numbers: two with the same names
        on it are one array or lie apart, and the answer is right for both. A view counts in its own way, so it has to be the same one."""
        way = [k if isinstance(k, str) or isinstance(k, tuple) and k[0] != "in" else None for k in p.way if not (isinstance(k, tuple) and k[0] in self.cuts)]
        return (way, f"{p.c}.off", f"{p.c}.len") if loan(p.t) and not p.more else None

    # Calls.
    def argument(self, mode, n, t, a, at, lent):
        if "shared" in (mode, a[0]) and self.allowed is not a[2]:
            return self.argument_shared(mode, n, t, a, at, lent)
        g, edit = self.g, a[0] in ("edit", "shared") and a[0]
        x = a[2] if edit else a
        by_place = edit or not g.small(t) or loan(t)
        if bool(edit) != (mode != "read") or not (by_place and x[0] in ("name", "dot", "at", "cut", "as") and self.const(x) is None and not self.is_case(x)):
            return super().argument(mode, n, t, a, at, lent)
        p = self.place(x)
        if edit and p.mode not in ("var", "edit", edit):
            self.fail(at, f"{n} would change something that may not change")
        c = self.fit(p.t, p.c, t, at) if loan(t) else p.c if p.t == t else self.fail(at, f"{n} is {say(t)}, not {say(p.t)}")
        if loan(t):
            c = c if self.settled(c) else self.hold(t, c)
        elif not p.exact:
            c = self.hold(t, c)
        if edit:
            now = c                                         # what is there afterwards. Of an array that was lent as a piece nothing is known then
            if loan(t) and not loan(p.t):
                now = f"(({self.g.c(p.t)}){{.v = {c}.v, .len = {c}.len}})" if listed(p.t) else f"{self.g.helper('any', p.t)}()"
            self.lending.append((p, "content" if loan(t) else "set", now))
        if loan(t) and p.into and self.telling is not None:
            self.telling[c] = p.into[-1]
        for root, way in p.places():
            lent.append((edit, root, (*way, ALL) if listed(p.t) and loan(t) else way, n, p, c, len(self.edits), not p.more))
        return t, c if loan(t) else f"&{c}", True

    def enter(self, g, d, params, texts, lent, at):
        gives, names, now = g.function(d)["gives"], {}, set()
        clear = d[0] != "extern" and g.clear(d)
        if hasattr(g, "proof_edges"):
            g.proof_edges.setdefault(self.d[2], {})[d[2]] = clear
        if waits(d[5]):
            self.fail(at, "a proof does not know what a function that waits may do")
        if d[0] != "extern":
            for (mode, n, t), c in zip(params, texts):
                if g.small(t) and not (mode != "read" and not loan(t)):
                    c = c if self.settled(c) else self.hold(t, c)
                if loan(t):
                    now.add(c)                          # this is what is there as the call begins, so `==` tells all of it
                names[n] = self.as_place(Name(t, f"(*{c})" if c.startswith("&") else c, "read"), not loan(t))
        else:
            i = 0
            for _, _, t in params:
                if loan(t):
                    i += 2
                    continue
                if not texts[i].startswith("&") and not self.settled(texts[i]):
                    self.hold(t, texts[i])
                i += 1
        path, self.path, other = self.path, [Frame([], names=names)], self.orelse
        self.orelse = other if self.telling_all else None
        sure, self.sure = self.sure, True
        now -= self.were
        self.were |= now
        if any(s[2][0] == "every" for s in facts(d[5], "needs")):
            for c in texts:
                if c in self.telling:
                    self.tell(self.telling[c])
        for s in facts(d[5], "needs"):
            if not self.telling_all:
                self.check(s[2], self.stop(NEEDS, at, self.code(NEEDS, s[1])))
            elif s[2][0] == "every":                        # a fact about each place that asks about each place: then it says nothing
                self.put(f"goto {other};")
            else:                                           # nor does it for a place where the function can't be asked
                self.check(s[2], f"goto {other}")
        self.sure = sure
        self.were -= now
        if d[0] != "extern" and not clear:
            self.was(d, names, params, texts)
        self.path = path
        if d[2] in g.circle(self.d[2]):                     # it ends if there is a number that every such call moves the same way
            say_ = lambda key, x: self.put(f'__CPROVER_assert({x}, "deep {key}:{d[2]} {self.code(LONG, at)}");')
            say_("0", "0")
            for n, p in self.given_names.items():
                q = names.get(n)
                if p.mode == "read" and word(p.t) or loan(p.t):
                    same, x, y = q and p.t == q.t, *((f"{p.c}.len", f"{q.c}.len") if q and loan(p.t) and loan(q.t) else (p.c, q and q.c))
                    say_(f"{n}>", f"{y} > {x} && {y} <= {DEEP} && {x} >= 0" if same and not loan(p.t) else "0")
                    say_(f"{n}<", f"{y} < {x} && {x} <= {DEEP} && {y} >= 0" if same else "0")
                    if len(g.circle(d[2])) > 1:             # not every one of them has to move it, if it never goes back
                        say_(f"{n}>=", f"{y} >= {x} && {y} <= {DEEP} && {x} >= 0" if same and not loan(p.t) else "0")
                        say_(f"{n}<=", f"{y} <= {x} && {x} <= {DEEP} && {y} >= 0" if same else "0")
                    say_(f"{n}/", f"{y} < {x} && {y} >= 0 && {y} <= {x} / 2 + {x} % 2" if same else "0")        # half of it, and that can't go on for more than HALVES calls
        if clear:
            self.orelse = other
            return super().enter(g, d, params, texts, lent, at)
        types, writes = {n: t for _, n, t in params}, self.g.writes.get(g.cname(d))
        for edit, root, way, n, p, c, *_ in lent:           # it is over, and whatever it may change is anything now
            ways = writes[n] if writes else [()]            # all of it, if nobody knows yet
            if not edit or not ways:
                continue
            if loan(types[n]):                              # `gives` speaks of the loan, so it has to hold what is there now
                span = p.span or p.near == f"{p.c}.v" and (p.t[1], f"{c}.off", f"{c}.len")
                self.put(f"{c}.v = {self.anew(types[n][1])};")
                if self.counted(p) and p.near and p.near != f"{p.c}.v" and span and p.near.t == types[n][1]:       # a piece, and the elements around it stay as they are
                    self.put(f"{p.near} = {self.g.on('frame', p.near.t)}({c}.v, {p.near}, {span[1]}, {span[2]});")
                elif p.exact:
                    self.put(f"{p.c}.v = {c}.v;" if self.g.vague(p.t) or listed(p.t) else self.anything(p.t, p.c))
                elif p.near:
                    self.put(f"{p.near} = {c}.v;") if p.near == f"{p.c}.v" else self.moved(p.near, p.span)
                self.written(p)
                continue
            for w in ways:                                  # the place itself, or the copy of it that was lent
                q, x, there, inside = p, c, True, ()
                for k in w:
                    if not isinstance(k, (str, int)) or self.g.vague(q.t) or listed(q.t):
                        there = MORE if k == MORE and listed(q.t) else False
                        inside = (("in", None),) * (listed(q.t) and k != MORE and dies(k))     # only its elements, so whoever calls us knows that it is as long as before
                        break
                    t, more = (dict(self.g.fields(q.t))[k], f".{cid(k)}") if isinstance(k, str) else (q.t[1], f".a[{k}]")
                    q, x = self.like(q.step(t, q.c + more, k), q), x + more
                self.around(q.t, x, there)
                if not p.exact and p.near:
                    self.moved(p.near, p.span)
                self.written(q, *[MORE] * (there == MORE), *inside)
        r = (self.own if g.owns(gives) else self.hold)(gives, g.answer(d, gives, [(n.t, n.c) for n in names.values()]) if g.pure(d) else f"{g.helper('any', gives)}()") if gives else None
        if g.pure(d):
            self.folded(d, gives, r, names, [names[n].c if g.small(t) else c for (_, n, t), c in zip(params, texts)])
        self.path = [Frame([], names=names)]
        mine, self.gives, self.d, me = self.gives, gives, d, self.d
        self.were |= now                                    # and this is what is there when it is over
        self.given(r, NO, names)
        few = {n: self.as_place(Name(p.t, p.c, "read"), True) for edit, _, _, n, p, *_ in lent if edit and p.exact and self.plain(p.t) and loan(types[n])}
        if few:                                             # it was said of a piece, and is so for the array that has been lent
            self.d = *d[:5], again(facts(d[5], "gives")), *d[6:]
            self.g.kept_alive.append(self.d)
            self.given(r, NO, {**names, **few})
        self.were -= now
        self.gives, self.d, self.path, self.orelse = mine, me, path, other
        return gives, r or ""

    # Facts.
    def stop(self, kind, at, more=0):
        return f"stops({self.code(kind, at)}, {more})"

    def s_needs(self, s):
        self.leading(s, self.d[5], "function")
        if self.d[0] != "fn":
            super().s_needs(s)
        self.fact(s, NO)

    def s_once(self, s):
        """The plain order is what it means, and whether the rules hold was looked at before."""

    def s_note(self, s):
        """What it looks at has to be there. But only `run` and the last run of `ask` look, so everything else goes on without it."""
        self.put("if (nondet_bool()) {")
        for e in s[2]:
            if e[0] != "str":
                self.hold(*self.expr(e))
        self.put("__CPROVER_assume(0); }")

    def s_assert(self, s):
        self.check(s[2], self.stop(1, s[1]))

    # Loops.
    def turn(self, body, head, tail):
        """One turn, from any state that `keep` allows. Then it has to be so again, and that is as far as a proof has to look."""
        end = self.path[-1].labels[1]
        out, self.out, wrote, self.wrote = self.out, [], self.wrote, []
        self.moves += 1
        head()
        self.put("{")
        self.block(body)
        self.put(f"}} {self.path[-1].labels[0]}:;")
        tail()
        for f in facts(body, "keep"):
            self.fact(f, self.stop(FACTS["keep"], f[1]))
        now, self.out, mine = self.out, out, list(dict.fromkeys(self.wrote))
        self.moves += 1
        self.wrote = wrote + mine
        for root, way in mine:
            self.lose(root, way, True)
        return now, mine, end

    def words(self, places):
        """The numbers among these places, and the lengths of the lists."""
        there = [("u32", f"{c}.len") if listed(t) else (t, c) for t, c, there in [self.where(*x) for x in places] if there]
        return [x for x in dict.fromkeys(there) if word(x[0])]

    def words_inside(self, places):
        """The numbers in the records among these places."""
        out, todo = [], [(t, c) for t, c, there in [self.where(*x) for x in places] if there is True]
        while todo:
            t, c = todo.pop(0)
            if isinstance(t, tuple) and t[0] == "struct" and self.g.decls[t[1]][0] == "struct":
                more = [(x, f"{c}.{cid(n)}") for n, x in self.g.fields(t)]
                out, todo = out + [x for x in more if word(x[0])], todo + more
        return list(dict.fromkeys(out))[:12]

    def s_while(self, s):
        self.path.append(Frame(loop=s, labels=(self.fresh("go"), self.fresh("end"))))
        self.kept(s[3])
        start = len(self.out)

        def head():
            self.put(f"if (!{self.value(s[2], 'bool')}) goto {self.path[-1].labels[1]};")
        now, mine, end = self.turn(s[3], head, lambda: None)
        mark = len(self.out)
        self.kept(s[3], NO)
        now += self.content_guesses(start, mark, s, mine) + self.guesses_and_phases(start, s, self.words(mine))       # in this order, because `mark` counts lines, and what goes in at `start` moves them
        # @ref LLP 0068.034.000#trial — partial correctness cuts only after the inductive safety obligations.
        if getattr(self.g, "partial", False):
            self.out += now
            self.put(f"{NO}; {end}:;")
            self.path.pop()
            return
        # @ref LLP 0068.031.001#trial — one fixed finite rank must progress on every continuing path.
        up, words = f'"ends {self.code(LONG, s[1])}"', []
        words += [(c, self.hold(t, c)) for t, c in self.words(mine) + self.words_inside(mine)]
        ways = rankings(words) + self.distances(s, self.words(mine))
        self.out += now
        # The last turn may do what it likes: a walk that ends at NONE moves up there.
        edits, wrote = len(self.edits), len(self.wrote)
        out, self.out = self.out, []
        goes_on = self.value(s[2], "bool")
        again, self.out = self.out, out
        if len(self.edits) == edits and len(self.wrote) == wrote:
            self.out += again
            self.put(f"if (!{goes_on}) {NO};")
        self.put(" ".join([f"if (ASKED({self.code(LONG, s[1])})) {{", *(f"__CPROVER_assert({x}, {up});" for x in ways), f"}} {NO}; {end}:;"]))
        self.path.pop()

    def s_for(self, s):
        _, at, name, lo, hi, body = s
        self.path.append(Frame(loop=s, labels=(self.fresh("go"), self.fresh("end"))))
        if self.const(lo) is not None and self.const(hi) is None:
            t, y = self.expr(hi)
            x = self.value(lo, t)
        else:
            (t, x), (t2, y) = self.pair(lo, hi)
            t, x, y = self.alike(t, x, t2, y, at)
        i, last, first = self.local(s, name, t, at if name != "_" else None), self.local(s, " end", t), self.fresh("first")
        self.bind(name, t, i, "let")
        self.fixed |= {i, last}
        self.put(f"{i} = {x}; {last} = {y}; {self.g.c(t)} {first} = {i};")
        self.kept(body)
        start = len(self.out)
        now, mine, end = self.turn(body, lambda: self.put(f"if (!({i} < {last})) goto {self.path[-1].labels[1]};"), lambda: self.put(f"{i}++;"))
        self.put(f"{i} = any_{t}(); __CPROVER_assume({i} == {first} || {first} < {i} && {i} <= {last});")
        mark = len(self.out)
        self.kept(body, NO)
        now += self.content_guesses(start, mark, s, mine, (t, i, first)) + self.guesses_and_phases(start, s, self.words(mine), (t, i, first))
        self.out += now
        self.put(f"{NO}; {end}:;")
        self.path.pop()


def prelude():
    """Every check as a question of its own, and memory that is made of numbers."""
    L = ["#define PROVE 1", "static inline int AT(int check) { return check; }", HEAD, "#ifndef COMES_BACK\n#define COMES_BACK\n#endif\n#ifdef ROUGH\n#define ROUGHLY(any, ...) any()\n#else\n#define ROUGHLY(any, ...) (__VA_ARGS__)\n#endif", f'#include "{HERE}/rt.h"', PRODUCTS, "bool nondet_bool(void); u32 nondet_u32(void); static u32 ANY1, ANY2;",
         "#ifndef VER\n#define VER u16\n#endif",                  # the number of what an array holds. No way through a function has that many different ones
         "static bool any_bool(void) { return nondet_u64() & 1; }", "static Luck any_Luck(void) { return (Luck){0}; }",
         "u64 __CPROVER_uninterpreted_bool(VER v, u32 i); static bool get_bool(VER v, u32 i) { return v ? __CPROVER_uninterpreted_bool(v, i) & 1 : 0; }",
         "#ifdef UNSEEN\n#define ALIKE(yes, whole) ({ bool y_ = (yes); __CPROVER_assume(y_ == (whole)); y_; })\n#else\n#define ALIKE(yes, whole) (yes)\n#endif",
         "#define ix(i, n, at) ({ u64 i_ = (i), n_ = (n); if (i_ >= n_) stops(at, 0); i_; })"]
    for t, w in (("f32", "u32"), ("f64", "u64")):
        L.append(f"static {t} any_{t}(void) {{ return of_bits_{w}(({w})nondet_u64()); }}")
        L.append(f"{w} __CPROVER_uninterpreted_{t}(VER v, u32 i); static {t} get_{t}(VER v, u32 i) {{ return v ? of_bits_{w}(__CPROVER_uninterpreted_{t}(v, i)) : 0; }}")
        L += [f"#define to_{a}_{b}(a, at) ({{ {a} r_; if (!try_{a}_{b}(a, &r_)) stops(at, 0); r_; }})" for u in BITS for a, b in ((t, u), (u, t))]
    for t in BITS:
        L.append(f"static {t} any_{t}(void) {{ return ({t})nondet_u64(); }}")
        L.append(f"{t} __CPROVER_uninterpreted_{t}(VER v, u32 i); static {t} get_{t}(VER v, u32 i) {{ return v ? __CPROVER_uninterpreted_{t}(v, i) : 0; }}")
        L += [f"#define {op}_{t}(a, b, at) ({{ {t} r_; if (!try_{op}_{t}(a, b, &r_)) stops(at, 0); r_; }})" for op in CHECKED.values()]
        L += [f"#define to_{t}_{u}(a, at) ({{ {t} r_; if (NARROW(a, {u}, &r_)) stops(at, 0); r_; }})" for u in BITS]
    return "\n".join(L)


LOUD = "#undef stops\n#define stops(at, more) ({ if (ASKED(at)) __CPROVER_assert(0, \"at \" #at \" \" #more); __CPROVER_assume(0); })"
QUIET = f"#undef stops\n#define stops(at, more) {NO}"      # a function that is seen through has its own question


def question(g, d):
    """The C that asks about one function, with only what it takes. Or why it cannot be asked."""
    if waits(d[5]):
        raise Wrong(d[1], "a proof does not know what happens while it waits")
    made, calls, todo = g.function(d), [], [g.cname(d)]
    while todo:
        name = todo.pop()
        why = g.made[name].get("why")
        if why:
            raise Wrong(d[1], why)
        calls.append(name)
        todo += [n for n in sorted(g.made[name]["calls"]) if n not in calls and n not in todo]
    lost = g.lost(d)
    if lost:
        raise Wrong(d[1], f"the question lost this check: {g.where(min(lost) & 0xffffff)}: {KINDS[min(lost) >> 24]}. That is a mistake in the tool")
    given, args = [], []
    for mode, n, t in g.params(d):
        given.append(f"{g.c(t)} p_{n} = {g.helper('any', t)}();")
        args.append(f"p_{n}" if loan(t) or g.small(t) and mode == "read" else f"&p_{n}")
    text = "\n".join([QUIET, *blind(g, g.bodies(calls[1:])), LOUD, f"static {made['head']} {{\n{made['text']}\n}}",
                      f"void question(void) {{ ANY1 = any_u32(); ANY2 = any_u32(); __CPROVER_assume(ANY1 <= MOST && ANY2 <= MOST); choose(); //CHOOSE\n{' '.join(given)} {g.cname(d)}({', '.join(args)}); COMES_BACK }}"])
    parts = types_of(g)
    text, head, middle, last = folding(g, text)
    more = machinery(g, text)
    text = text.replace("//CHOOSE", "FOLD(0, choose_folds();)" if last else "")
    parts[" folds"] = middle                                # after the types, and before what is done to a content
    parts.update(g.consts)
    parts.update(g.helpers)
    need = {" folds"} | needed(parts, text + more + middle + last)
    return "\n".join([prelude(), f"//KNOWN {more}", PLACES.rstrip(), head, *(x for n, x in parts.items() if n in need), text, last]) + "\n"


MANY = ThreadPoolExecutor(min(24, AT_ONCE[0]))                              # questions to the prover side by side, for all functions together


BACK = '#define COMES_BACK __CPROVER_assert(0, "comes back");\n'      # one question asks if a function comes back at all


def answer(cbmc, text, seconds, said=None):
    """What stays open, once nothing is asked any more."""
    said, memory = said or Said(), {}

    def ask(text, seconds):
        """That there is always enough memory is nothing that anybody could show, so it doesn't keep the others waiting."""
        got = said.ask(text, lambda: asked(cbmc, text, seconds, said.jobs), seconds, about(text))
        if not isinstance(got, dict):
            return got
        mine = [x for x in got["open"] if int(x[0]) >> 24 == MEMORY]
        memory.update((x[0], x) for x in mine)
        return {**got, "open": [x for x in got["open"] if x not in mine]}
    try:
        ask.drop = said.drop
        got = answered(ask, text, seconds)
        return {**got, "open": sorted([*got["open"], *memory.values()])} if isinstance(got, dict) else got
    finally:
        said.stop()


def answered(ask, text, seconds):
    """First without working out what floats and lanes give: what is known of all of them is often enough, and that takes no time. What this can't show is
    asked again with all of it. If that takes too long, what the first one couldn't show may fail."""
    hard = re.search(r"\b(times|over|plus|minus)_f\d\d\(|\bROUGHLY\(|\bROUGH_PRODUCT\(", text[text.index("#undef stops"):])
    rough = "#define ROUGH\n" if hard else ""
    race = Race(ask, MANY, text, seconds, rough)
    others = f"#define SAYS(k) 1\n#define ASKED(x) (1{''.join(f' && (x) != {c}' for c in race.codes)})\n" if race.codes else left(None)

    def other_checks():
        """First without looking into what is called. What that shows is shown, and only the rest is asked about again."""
        first = ask(UNSEEN + rough + others + with_(text, ()), seconds) if race.blind else None
        if not isinstance(first, dict):
            return ask(rough + BACK + others + with_(text, ()), seconds)
        if "SEEN" in text or "//EACH" in text:              # it may be a fact about an element
            alone = lambda c: ask("#define CONTENT\n" + UNSEEN + rough + NUMBERS.format(c) + with_(text, ()), seconds)
            first["open"] = [x for x in first["open"] if len(first["open"]) > 8 or (y := alone(x[0])) is None or not isinstance(y, dict) or y["open"]]
        rest = ask(rough + BACK + "#define SAYS(k) 1\n" + left(first) + with_(text, ()), seconds if first["open"] else min(SOON, seconds))
        return {**rest, "looked": first["looked"]} if isinstance(rest, dict) else {**first, "back": True, "late": first["open"]}
    got = race.run(other_checks)
    if isinstance(got, dict) and not got["open"] and not got["again"]:
        return got
    back = "" if isinstance(got, dict) else BACK
    got = better(lambda x: ask(rough + back + left(got) + x, seconds), text, got)
    if isinstance(got, dict) and (got["open"] or got["again"]) and ("SEEN" in text or "//EACH" in text):       # and now with what is known of elements
        more = lambda x, limit: ask("#define CONTENT\n" + rough + x, limit)
        if "//EACH" in text or "//COUNTS" in text:
            for rough, all_ in ((rough, False), ("", False), (rough, True), ("", True)) if hard else (("", False), ("", True)):
                if not got.get("known") or got["open"]:     # perhaps it takes what the lanes really are, or guesses that need each other
                    got = apart(more, MANY, text, got, seconds, all_)
        else:                                               # there are no facts about them, but what was written there may still be known
            x = more("#define SAYS(k) 0\n" + left(got) + with_(text, got["on"]), min(5, seconds))
            got = {**got, "open": x["open"], "again": x["again"]} if isinstance(x, dict) else {**got, "late": got["open"]}
    if not hard or isinstance(got, dict) and all(text.rindex(f"AT({c})") < hard.start() + text.index("#undef stops") for x in got["open"] + got["again"] for c in x[:1]):
        return got                                          # what is open stands before all of that
    exact = ask("#define SAYS(k) 1\n" + left(got) + with_(text, got["on"] if isinstance(got, dict) else (), True), seconds)
    if isinstance(exact, dict) and not isinstance(got, dict):       # nobody has said yet if it ever comes back. No answer to that is no `no`
        ends = ask(BACK + "#define SAYS(k) 0\n#define ASKED(x) 0\n" + with_(text, ()), min(SOON, seconds))
        return {**exact, "back": not isinstance(ends, dict) or ends["back"]}
    if isinstance(exact, dict):
        return {**exact, "looked": got["looked"], "back": got["back"]}
    return {**got, "late": got["open"]} if isinstance(got, dict) else got


def left(got):
    """Only these checks are still a question. What has been shown stays shown when more is known."""
    if not isinstance(got, dict):
        return "#define SAYS(k) 1\n#define ASKED(x) 1\n"
    return f"#define ASKED(x) ({' || '.join(f'(x) == {c}' for x in got['open'] for c in x[:1]) or '0'})\n"


def about(text):
    """The check that a question is about, if it is about one."""
    one = re.search(r"^#define ASKED\(x\) \(x\) == (\d+)$", text[:text.index("#define PROVE")], re.M)
    return one and one[1]


def asked(cbmc, text, seconds, jobs=()):
    """What the prover says: which checks may fail. If it takes too long, the seconds that it has worked, or None if it was stopped before, and a string if it gives up."""
    with tempfile.TemporaryDirectory() as folder:
        c = Path(folder, "question.c")
        mark = about(text)
        if UNSEEN in text:                                  # what is in there reads nothing now, so it needs no places either
            text = BODY.sub(r"\1", text)
        if "#define MINE(x)" in text:                       # see facts.py
            text = re.sub(r"^#define ASKED\(x\) (.*)$", r"#define ASKED(x) (MINE(x) && (\1))", text, flags=re.M)
        c.write_text(placed(text, {int(k) for k in re.findall(r"#define G(\d+) 1", text)}))
        try:
            done = run([str(cbmc), str(c), "--function", "question", "--unwind", "66", "--unwinding-assertions", "--no-standard-checks", "--no-self-loops-to-assumptions",
                           "--object-bits", "12", "--slice-formula", "--sat-solver", "cadical", "--verbosity", "4"], seconds, jobs, mark)
        except sp.TimeoutExpired as e:
            return seconds if e.timeout == seconds else None
    said = re.findall(r"^\[\S+\] (?:line \d+ )?(.*): (SUCCESS|FAILURE)$", done.stdout, re.M)
    if "VERIFICATION" not in done.stdout or not said:
        if "CONVERSION ERROR" in done.stderr + done.stdout or "PARSING ERROR" in done.stderr + done.stdout:
            print("a mistake in the tool, so less is shown than could be:", (done.stderr + done.stdout).strip()[-400:], file=sys.stderr)
        return "the prover gave up: " + ((done.stderr.strip() or done.stdout.strip()).splitlines() or [f"exit {done.returncode}"])[-1][:200]
    if any("unwinding" in what and how == "FAILURE" for what, how in said):
        return "the prover gave up on a loop of its own"
    ends = {what for what, how in said if what.startswith("ends") and how == "SUCCESS"}
    failed = sorted({what for what, how in said if how == "FAILURE"} - ends)
    deep, bad = {}, set(failed)                             # for each call in the circle: whom, where, and what is shown of its numbers
    for x in dict.fromkeys(what for what, _ in said if what.startswith("deep")):
        (way, whom), code = x.split()[1].split(":"), CODE.findall(x)[0]
        deep.setdefault((whom, code), []).extend([way] * (x not in bad))
    return {"on": [], "guess": [int(x.split()[1]) for x in failed if x.startswith("guess ")], "open": [CODE.findall(x) for x in failed if x.split()[0] in ("at", "ends")], "back": "comes back" in failed, "looked": len({x.split(":")[0] if x.startswith("deep") else x for x, _ in said if not x.startswith("guess")} - {"comes back"}),
            "calls": [[whom, code, sorted(ways)] for (whom, code), ways in deep.items()], "again": [CODE.findall(x) for x in failed if x.startswith("deep 0")]}


BY = "stops.py", "progress.py", "race.py", "guess.py", "points.py", "content.py", "counts.py"         # what makes many questions of one


def known(cbmc, text, seconds):
    """The same, but a question that was asked before is not asked again. It is still the same one if only its lines have moved."""
    codes = list(dict.fromkeys(CODE.findall(text)))
    number = {c: str(int(c) >> 24 << 24 | i) for i, c in enumerate(codes)}
    same = re.sub(r"(\bAT\(|\bSEEN_|//EACH |//COUNTS )(\d+)", lambda m: m[1] + number[m[2]], text)
    code = {n: c for c, n in number.items()}
    final = lambda got: isinstance(got, dict) and all(int(x[0]) >> 24 == MEMORY for x in got["open"]) and all({w[-1] for w in ways} & set("<>/0") for *_, ways in got["calls"])
    got, there = remembered(place(cbmc, same, by=BY), lambda said: answer(cbmc, same, seconds, said), final)
    if isinstance(got, dict):
        got = {**got, "calls": [[whom, code[x], ways] for whom, x, ways in got["calls"]], **{k: [[code[x] for x in xs] for xs in got[k]] for k in ("open", "again", "late") if k in got}}
    return got, there


class Deep(int):
    """How many calls there can be in one another, and what that comes from: a number that moves at most `moves` times, and who hands it on to whom as it is in between."""
    moves, on = 1, {}


def handed_on(ring, got, way):
    """For each function in a circle: whom it calls without moving this number, and from where. And the calls that may move it the wrong way."""
    on, lost = {n: {} for n in ring}, []
    for n in sorted(ring):                                    # in the same order each time
        for whom, code, ways in got[n]["calls"]:
            if "0" not in ways and way not in ways:         # with "0" it never gets there
                on[n].setdefault(whom, code)
                lost += [(n, whom, code)] * (way + "=" not in ways)
    return on, lost


def around(on):
    """A way from a function back to it, or None."""
    left = set(on)
    while end := {n for n in left if not on[n].keys() & left}:
        left -= end
    if not left:
        return None
    path = [min(left)]
    while (n := min(on[path[-1]].keys() & left)) not in path:
        path.append(n)
    return path[path.index(n):]


def longest(on, weigh):
    """The most that a way without a circle weighs."""
    known = {}

    def far(n):
        if n not in known:
            known[n] = weigh(n) + max(map(far, on.get(n, ())), default=0)
        return known[n]
    return max(map(far, on), default=0)


def at_most(g, name, way):
    """What this number is at most in this function, if it says so to whoever calls it."""
    mine = {n for _, n, _ in g.params(g.decls[name])}       # its own names come before a constant that is called the same
    said = [n - (s[2][2] == "<") for s in facts(g.decls[name][5], "needs") if s[2][0] == "bin" and s[2][2] in ("<", "<=") and s[2][3][0] == "name" and s[2][3][2] == way[:-1] and (n := g.const(s[2][4], mine.__contains__)) is not None]
    return max(0, min([DEEP, *said])) if said else None


def ends(g, name, got):
    """Does it ever come back if it can call itself? Yes if there is a number that no call in the circle moves the wrong way, and no calls lead around without one that moves it. And how deep that goes at most."""
    ring = g.circle(name)
    if not ring or not all(isinstance(got.get(n), dict) for n in ring):
        return 0
    best = 0
    for way in sorted({w.rstrip("=") for n in ring for _, _, ways in got[n]["calls"] for w in ways} | {"/"}):
        on, lost = handed_on(ring, got, way)
        if lost or way[-1] == "/" and any(on.values()) or around(on):
            continue
        moves = 1 + (HALVES if way[-1] == "/" else max(DEEP if (most := at_most(g, n, way)) is None else most for n in ring))
        deep = Deep(moves * longest(on, lambda n: 1) - 1 or 1)
        deep.moves, deep.on = moves, on
        best = min(best or deep, deep)
    return best


def nearly(g, ring, got):
    """What is missing until such a circle comes to an end, if most of its calls move the same number: which of them hand it on as it is all the way around, or where it may go the other way."""
    if not all(isinstance(got.get(n), dict) for n in ring):
        return
    calls, best = sum("0" not in ways for n in ring for *_, ways in got[n]["calls"]), None
    for way in sorted({w.rstrip("=") for n in ring for *_, ways in got[n]["calls"] for w in ways if w[-1] in "<>="}):
        on, lost = handed_on(ring, got, way)
        moved = sum(way in ways for n in ring for *_, ways in got[n]["calls"])
        if moved and 2 * len(lost) <= calls and (best is None or (len(lost), -moved) < best[0]):
            best = (len(lost), -moved), way, on, lost
    if not best:
        return
    _, way, on, lost = best
    name, line = way[:-1], lambda code: g.where(int(code) & 0xffffff)
    silent = [n for n in sorted({a for a, _, _ in lost}, key=lambda n: g.decls[n][1]) if at_most(g, n, way) is None and name in {p for _, p, t in g.params(g.decls[n]) if word(t)}]
    if silent:
        yield f"    It may, if each of these says how large `{name}` can be, as in `needs {name} <= {DEEP}`: " + ", ".join(map(said, silent))
    elif lost:
        yield f"    It would, if `{name}` never went {'up' if way[-1] == '<' else 'down'} and were at most {DEEP}. Nobody knows that where " + ", ".join(f"{said(a)} calls {said(b)} ({line(c)})" for a, b, c in lost[:4]) + f", and in {len(lost) - 4} more places" * (len(lost) > 4)
    elif path := around(on):
        yield f"    `{name}` stays as it is from " + ", ".join(f"{said(a)} to {said(b)} ({line(on[a][b])})" for a, b in zip(path, [*path[1:], path[0]]))


def look(cbmc, path, only, names, seconds, keep=None, room=None, laws=(), explain=None, model=None, query=None):
    """Ask about these functions, or about all of them, and tell what stays open. `room` tells how much stack they take, and `laws` are asked about as well."""
    g, start = (model or Model)(path), time.perf_counter()
    if explain is not None:
        g.proof_edges = {}
    if laws:
        from lawful import as_functions
        as_functions(g, laws)
    # A fast body ships only if it stops where the plain one does, so what is said about that one is said about both.
    called_so = {n for d in g.fns("fn", "pub", "law") for n in called(d[5]) if n[-5:] == "_fast"} if g.fast else ()       # somebody may call it by its name
    every = [d for d in g.fns("fn", "pub") if d[2] in only or d[2][:-5] not in g.fast or d[2][-5:] != "_fast" or d[2] in called_so]
    fns = [d for d in every if (not only or d[2] in only) and (not names or Path(g.files[d[1] >> 16]).stem in names)]
    asked, told, got = {}, {}, {}

    def ask(pool, these):
        for d in these:
            try:
                asked[d[2]] = question(g, d)
            except Wrong as e:
                told[d[2]] = f"cannot be asked, because {e.what}"
            if keep and d[2] in asked:
                keep.mkdir(exist_ok=True)
                (keep / f"{d[2]}.c").write_text(asked[d[2]])
        these, late = [d[2] for d in these if d[2] in asked], time.perf_counter() + PATIENT
        for k, (n, x) in enumerate(zip(these, pool.map(lambda n: (query or known)(cbmc, asked[n], seconds), these))):
            got[n] = x
            if time.perf_counter() > late:
                late = time.perf_counter() + PATIENT
                saved = " What is known is kept, also if this is stopped" if query is None else ""
                print(f"{k + 1} of {len(these)} functions have an answer after {time.perf_counter() - start:.0f} s.{saved}", file=sys.stderr, flush=True)
    with ThreadPoolExecutor(min(8, AT_ONCE[0])) as pool:
        stack = pool.submit(room or dict)
        ask(pool, fns)
        rings = {d[2]: g.circle(d[2]) for d in fns if d[2] in got and isinstance(got[d[2]][0], dict) and got[d[2]][0]["again"]}
        more = {n for r in rings.values() if len(r) <= RING for n in r} - {d[2] for d in fns}       # whether it ends, only all of them can tell together
        ask(pool, [d for d in every if d[2] in more])
    stack = stack.result()
    leads = getattr(stack, "leads", [])                     # see leads.py
    if stack:
        stack = stack({n: ends(g, n, {m: x for m, (x, _) in got.items()}) for d in every if d[2] in got for n in [d[2]] if g.circle(n)})
    before, got, needs, deep, only_deep = sum(old for _, old in got.values()), {n: x for n, (x, _) in got.items()}, [], {}, set()
    for d in fns:
        x = got.get(d[2])
        if d[2] in told:
            continue
        if not isinstance(x, dict):
            told[d[2]] = x or f"no answer in {seconds:g} s"
            continue
        again = [] if ends(g, d[2], got) else x["again"]
        around = len(rings[d[2]]) if again else 0
        if around > MANY_CALL and x["looked"]:              # nearly everything calls everything, so that is said once and not for each call
            deep[d[2]], again = rings[d[2]], []
        checks, lines, far = x["open"] + again, set(), set()
        if any(int(code) >> 24 == MEMORY for code, *_ in checks):
            needs.append(d[2])                              # nobody can show that there will be enough, so it is said once
        for code, *others in [x for x in checks if int(x[0]) >> 24 != MEMORY]:
            (far if [code, *others] in again else lines).add(f"\n    {g.where(int(code) & 0xffffff)}: {KINDS[int(code) >> 24] if [code, *others] in again else open_check(d, int(code))}{f' within {DEEP} calls' if [code, *others] in again else ''}" + "".join(f", {g.where(int(y) & 0xffffff)}" for y in others) + (" (or not: no answer in time)" if [code, *others] in x.get("late", []) else ""))
        if stack.get(d[2], 0) > THREAD:
            lines.add(f"\n    {g.where(d[1])}: takes {stack[d[2]] / (1 << 20):.1f} MB of stack, and a thread may have only {THREAD >> 10} KB")
        if lines or far:                                    # what may only go too deep is no check of the program, so it comes last
            deeper = f"{len(far)} call{'s' * (len(far) > 1)} may go too deep" if far else ""
            told[d[2]] = ", and ".join([f"{len(lines)} of {x['looked'] + (d[2] in stack)} checks may fail"] * bool(lines) + [deeper] * bool(far)) + "".join(sorted(lines) + sorted(far))
        elif not x["back"]:
            told[d[2]] = "nothing ever comes back from it, so there is nothing that it could be given"
        elif d[2] in deep:
            told[d[2]] = f"nobody knows whether its calls end within {DEEP}"
            only_deep.add(d[2])
    return SimpleNamespace(**locals())


def in_vain(x):
    """Whoever waits for a better answer hears how to get one."""
    if any(got.get("late") if isinstance(got, dict) else not got for got in x.got.values()):
        print(f"What had no answer after {x.seconds:g} s of work isn't asked again. `--seconds {3 * x.seconds:g}` gives it more")


def stops(*args, after=lambda x: None, **more):
    """The same, in words."""
    after(x := look(*args, **more))
    g, fns, every, told, got, stack, needs, before, start = x.g, x.fns, x.every, x.told, x.got, x.stack, x.needs, x.before, x.start
    for line in once_each(g, [(d, told[d[2]]) for d in fns if d[2] in told and d[2] not in x.only_deep], x.names or x.only or STD in g.path.resolve().parents):
        print(line)
    for ring in dict.fromkeys(frozenset(x.deep[n]) for n in x.deep):
        mine, asked = [d for d in fns if d[2] in x.only_deep and d[2] in ring], [d for d in fns if d[2] in ring]
        who = " and ".join([", ".join(said(d[2]) for d in mine[:3 if len(mine) != 4 else 4]), *[f"{len(mine) - 3} more"] * (len(mine) > 4)])
        print(f"{g.where((mine or asked)[0][1])} {who + (' fail' if mine[1:] else ' fails') + ' no check but one: ' if mine else ''}{len(ring)} functions call each other, and nobody "
              f"{'knows whether' if all(n in got for n in ring) else 'asked all of them if'} that ends within {DEEP} calls")
    for ring in dict.fromkeys(frozenset(g.circle(d[2])) for d in fns if isinstance(got.get(d[2]), dict) and got[d[2]]["again"] and not ends(g, d[2], got)):
        for line in nearly(g, ring, got):
            print(line)
    closed = len([d for d in fns if d[2] not in told])
    endless = {d[2] for d in every if g.circle(d[2]) and not ends(g, d[2], got) and (not isinstance(got.get(d[2]), dict) or got[d[2]]["again"])}      # also if nobody has an answer about it
    reach = {n for n in stack if endless and endless & (g.under(n) | {n})}             # whoever leads to one that may call itself for ever
    stack = {n: x for n, x in stack.items() if n not in reach}
    if reach:
        print(f"{len(reach)} may lead to more than {DEEP} calls in one another, so how much stack they take depends on what they are given: {', '.join(sorted(reach))}")
    for line in x.leads[:8]:
        print(line)
    if needs:
        print(f"{len(needs)} of {len(fns)} functions ask for memory, and stop if there is none left")
    if trusted := sorted({g.decls[n][2] for d in fns if d[2] not in told for n in called(d[5]) & g.decls.keys() if g.decls[n][0] in ("fn", "pub", "extern") and facts(g.decls[n][5], "gives")} - {d[2] for d in fns}):
        print(f"This stands on what {', '.join(sorted(map(said, trusted))[:4])}{f' and {len(trusted) - 4} more' * (len(trusted) > 4)} {'gives' if len(trusted) == 1 else 'give'}, and that wasn't asked about now")
    if g.raw and (taken := on_word(g, names := [d[2] for d in fns if d[2] not in told])):
        print(f"This is so if the instructions of {', '.join(sorted(map(said, taken)))} do what {'the function says' if len(taken) == 1 else 'these functions say'}. Nobody has looked at them")
        if first := begun(g, names):
            print(f"It also takes each device to be as it is made in {', '.join(map(said, first))}")
    at_the_door(g, [d for d in fns if d[2] not in told])
    in_vain(x)
    others = sorted({said(n) for f in stack for n in g.under(f) | {f} | set().union(*(called(g.decls[k][5]) for k in g.under(f) | {f} if k in g.decls)) if n in g.raw or g.decls.get(n, " ")[0] == "extern"})
    more = f" beside what {', '.join(others[:4])}{f' and {len(others) - 4} more' * (len(others) > 4)} {'takes' if len(others) == 1 else 'take'}, which nobody has counted" if others else ""
    print(f"{closed} of {len(fns)} functions fail no check, whatever they are given{stack and f', and take at most {-(-max(stack.values()) // 1024)} KB of stack{more}' or ''}{f'. {len(x.only_deep)} more fail none but how deep they call' * bool(x.only_deep)} ({time.perf_counter() - start:.1f} s" + (f", {before} known from before)" if before else ")"))
    if x.explain is not None:
        from explain import report
        report(x)
    return closed < len(fns)
